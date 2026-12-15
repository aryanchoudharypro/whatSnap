package main

import (
	"context"
	"crypto/aes"
	"crypto/cipher"
	"crypto/hmac"
	"crypto/pbkdf2"
	"crypto/rand"
	"crypto/sha256"
	"database/sql"
	"encoding/json"
	"errors"
	"log"
	"net"
	"sync"

	"go.mau.fi/whatsmeow/util/keys"
)

// App lock, like WA Web's (Settings > Privacy > App lock).
//
// WA Web encrypts the login's noise key with a key made from the password
// (PBKDF2-SHA256, 600,000 rounds), so the app can't connect again until the
// password is entered, and turning the lock off takes the password too.
// Forgetting it, or getting it wrong 10 times (AB prop
// web_screen_lock_max_retries), means logging out.
//
// whatSnap does the same: the noise key in whatsmeow_device is stored
// encrypted, and the lock itself (salt, password check, tries, auto-lock
// time) lives in each account's database, not in settings.json. While an
// account is locked its backend doesn't connect and answers nothing but the
// app lock commands, so removing a setting can't open it: without the
// password the only way back in is to log out and link again.

const (
	appLockIterations = 600000
	appLockMaxTries   = 10
	// WA Web's default auto-lock time (WAWebScreenLockTimerOptions).
	appLockDefaultDuration = 15 * 60
)

var appLockCheckLabel = []byte("whatsnap app lock")

const createAppLockTable = `CREATE TABLE IF NOT EXISTS app_lock (
	id INTEGER PRIMARY KEY CHECK (id = 1),
	salt BLOB NOT NULL,
	iterations INTEGER NOT NULL,
	pass_check BLOB NOT NULL,
	device_jid TEXT NOT NULL DEFAULT '',
	noise_iv BLOB,
	noise_pub BLOB,
	tries INTEGER NOT NULL DEFAULT 0,
	duration INTEGER NOT NULL DEFAULT 900
)`

// appLockSession holds the password while the app is unlocked with the lock
// on, so accounts linked or opened later get locked with it too, as WA Web
// keeps the derived key in memory (cachedPasscodeDerivedKey).
var appLockSession struct {
	sync.Mutex
	password []byte
}

type appLockRow struct {
	salt       []byte
	iterations int
	check      []byte
	deviceJID  string
	noiseIV    []byte
	noisePub   []byte
	tries      int
	duration   int
}

func (acc *Account) ensureAppLockTable() {
	if _, err := acc.db.Exec(createAppLockTable); err != nil {
		log.Printf("Account %s: couldn't create app_lock table: %v", acc.logName(), err)
	}
}

func (acc *Account) appLockRow() (*appLockRow, error) {
	var r appLockRow
	err := acc.db.QueryRow(`SELECT salt, iterations, pass_check, device_jid, noise_iv, noise_pub, tries, duration FROM app_lock WHERE id = 1`).
		Scan(&r.salt, &r.iterations, &r.check, &r.deviceJID, &r.noiseIV, &r.noisePub, &r.tries, &r.duration)
	if errors.Is(err, sql.ErrNoRows) {
		return nil, nil
	}
	if err != nil {
		return nil, err
	}
	return &r, nil
}

func appLockKey(password, salt []byte, iterations int) ([]byte, error) {
	return pbkdf2.Key(sha256.New, string(password), salt, iterations, 32)
}

func appLockCheck(key []byte) []byte {
	mac := hmac.New(sha256.New, key)
	mac.Write(appLockCheckLabel)
	return mac.Sum(nil)
}

// appLockCrypt encrypts or decrypts a noise private key. CTR keeps it at 32
// bytes, the only length whatsmeow loads; the stored public key tells a
// right password from a wrong one.
func appLockCrypt(key, iv []byte, in [32]byte) ([32]byte, error) {
	var out [32]byte
	block, err := aes.NewCipher(key)
	if err != nil {
		return out, err
	}
	cipher.NewCTR(block, iv).XORKeyStream(out[:], in[:])
	return out, nil
}

func lockRandom(n int) ([]byte, error) {
	b := make([]byte, n)
	_, err := rand.Read(b)
	return b, err
}

func (acc *Account) appLocked() bool { return acc.lockedByApp.Load() }

// loadAppLock runs when the account opens: an account with the lock on
// stays locked (no connection, no data for the app) until the password is
// given, unless the app was already unlocked this session.
func (acc *Account) loadAppLock() {
	acc.ensureAppLockTable()
	row, err := acc.appLockRow()
	if err != nil || row == nil {
		return
	}
	acc.lockedByApp.Store(true)
	appLockSession.Lock()
	password := appLockSession.password
	appLockSession.Unlock()
	if password != nil {
		if ok, _ := acc.unlockWith(password); !ok {
			log.Printf("Account %s: app lock password differs from the other accounts'", acc.logName())
		}
	}
}

// unlockWith checks the password against this account's lock and, if it's
// right, puts the real noise key back in memory.
func (acc *Account) unlockWith(password []byte) (bool, error) {
	row, err := acc.appLockRow()
	if err != nil {
		return false, err
	}
	if row == nil {
		acc.lockedByApp.Store(false)
		return true, nil
	}
	key, err := appLockKey(password, row.salt, row.iterations)
	if err != nil {
		return false, err
	}
	if !hmac.Equal(appLockCheck(key), row.check) {
		return false, nil
	}
	c := acc.wa()
	if c != nil && c.Store.ID != nil && row.deviceJID == c.Store.ID.String() && len(row.noiseIV) == aes.BlockSize {
		plain, err := appLockCrypt(key, row.noiseIV, *c.Store.NoiseKey.Priv)
		if err != nil {
			return false, err
		}
		kp := keys.NewKeyPairFromPrivateKey(plain)
		if !hmac.Equal(kp.Pub[:], row.noisePub) {
			log.Printf("Account %s: app lock password right but the noise key didn't decrypt", acc.logName())
			return false, errors.New("the login keys don't match the lock")
		}
		c.Store.NoiseKey = kp
	}
	acc.lockedByApp.Store(false)
	return true, nil
}

// lockWith turns the lock on for this account, or re-encrypts its noise key
// after it was linked again, with the password the app is unlocked with.
func (acc *Account) lockWith(password []byte, duration int) error {
	acc.ensureAppLockTable()
	row, err := acc.appLockRow()
	if err != nil {
		return err
	}
	if row == nil {
		salt, err := lockRandom(32)
		if err != nil {
			return err
		}
		row = &appLockRow{salt: salt, iterations: appLockIterations, duration: duration}
	}
	key, err := appLockKey(password, row.salt, row.iterations)
	if err != nil {
		return err
	}
	if row.check != nil && !hmac.Equal(appLockCheck(key), row.check) {
		return errors.New("wrong app lock password")
	}
	deviceJID := ""
	var iv, pub []byte
	c := acc.wa()
	tx, err := acc.db.Begin()
	if err != nil {
		return err
	}
	defer tx.Rollback()
	if c != nil && c.Store.ID != nil {
		deviceJID = c.Store.ID.String()
		if deviceJID == row.deviceJID && row.noiseIV != nil {
			iv, pub = row.noiseIV, row.noisePub
		} else {
			if iv, err = lockRandom(aes.BlockSize); err != nil {
				return err
			}
			sealed, err := appLockCrypt(key, iv, *c.Store.NoiseKey.Priv)
			if err != nil {
				return err
			}
			pub = append([]byte(nil), c.Store.NoiseKey.Pub[:]...)
			res, err := tx.Exec(`UPDATE whatsmeow_device SET noise_key = ? WHERE jid = ?`, sealed[:], deviceJID)
			if err != nil {
				return err
			}
			if n, _ := res.RowsAffected(); n != 1 {
				return errors.New("the login keys weren't found")
			}
		}
	}
	if _, err := tx.Exec(`INSERT INTO app_lock (id, salt, iterations, pass_check, device_jid, noise_iv, noise_pub, tries, duration)
		VALUES (1, ?, ?, ?, ?, ?, ?, 0, ?)
		ON CONFLICT(id) DO UPDATE SET device_jid = excluded.device_jid, noise_iv = excluded.noise_iv, noise_pub = excluded.noise_pub`,
		row.salt, row.iterations, appLockCheck(key), deviceJID, iv, pub, duration); err != nil {
		return err
	}
	return tx.Commit()
}

// removeLock turns the lock off for this account: the noise key is stored
// in the clear again. Only after the password was checked.
func (acc *Account) removeLock(password []byte) error {
	row, err := acc.appLockRow()
	if err != nil || row == nil {
		return err
	}
	key, err := appLockKey(password, row.salt, row.iterations)
	if err != nil {
		return err
	}
	if !hmac.Equal(appLockCheck(key), row.check) {
		return errors.New("wrong app lock password")
	}
	tx, err := acc.db.Begin()
	if err != nil {
		return err
	}
	defer tx.Rollback()
	c := acc.wa()
	if c != nil && c.Store.ID != nil && row.deviceJID == c.Store.ID.String() && row.noiseIV != nil {
		if _, err := tx.Exec(`UPDATE whatsmeow_device SET noise_key = ? WHERE jid = ?`, c.Store.NoiseKey.Priv[:], row.deviceJID); err != nil {
			return err
		}
	}
	if _, err := tx.Exec(`DELETE FROM app_lock`); err != nil {
		return err
	}
	return tx.Commit()
}

// relock disconnects the account and drops the real noise key from memory,
// so it can't connect again before the password is given.
func (acc *Account) relock() {
	row, err := acc.appLockRow()
	if err != nil || row == nil {
		return
	}
	acc.lockedByApp.Store(true)
	c := acc.wa()
	if c == nil {
		return
	}
	c.Disconnect()
	if c.Store.ID == nil || row.deviceJID != c.Store.ID.String() {
		return
	}
	var sealed []byte
	if acc.db.QueryRow(`SELECT noise_key FROM whatsmeow_device WHERE jid = ?`, row.deviceJID).Scan(&sealed) == nil && len(sealed) == 32 {
		c.Store.NoiseKey = keys.NewKeyPairFromPrivateKey(*(*[32]byte)(sealed))
	}
	acc.setConnState(connStateStopped, "whatSnap is locked.", 0)
}

// relockAfterLink keeps a newly linked account under the lock, once it has
// connected with its new keys.
func (acc *Account) relockAfterLink() {
	appLockSession.Lock()
	password := appLockSession.password
	appLockSession.Unlock()
	c := acc.wa()
	if password == nil || c == nil || c.Store.ID == nil {
		return
	}
	row, err := acc.appLockRow()
	if err == nil && row != nil && row.deviceJID == c.Store.ID.String() {
		return
	}
	if err := acc.lockWith(password, appLockDuration()); err != nil {
		log.Printf("Account %s: couldn't put the new link under the app lock: %v", acc.logName(), err)
	}
}

// wipeForLogout logs the account out on this computer only and deletes
// everything it stored, for a forgotten app lock password. The server can't
// be told (the login keys can't be read without the password); the phone
// shows the device until it is removed there or expires.
func (acc *Account) wipeForLogout() {
	if c := acc.wa(); c != nil {
		c.Disconnect()
	}
	rows, err := acc.db.Query(`SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%'`)
	if err == nil {
		var tables []string
		for rows.Next() {
			var name string
			if rows.Scan(&name) == nil {
				tables = append(tables, name)
			}
		}
		rows.Close()
		conn, err := acc.db.Conn(context.Background())
		if err == nil {
			conn.ExecContext(context.Background(), `PRAGMA foreign_keys = OFF`)
			for _, t := range tables {
				if t == "whatsmeow_version" {
					continue
				}
				if _, err := conn.ExecContext(context.Background(), `DELETE FROM "`+t+`"`); err != nil {
					log.Printf("Account %s: couldn't empty %s: %v", acc.logName(), t, err)
				}
			}
			conn.ExecContext(context.Background(), `PRAGMA foreign_keys = ON`)
			conn.Close()
		}
	}
	acc.db.Exec(`VACUUM`)
	acc.replaceWithFreshClient()
	acc.lockedByApp.Store(false)
	acc.broadcastEvent("needs_login", map[string]string{"reason": "app_lock"})
}

func appLockDuration() int {
	for _, acc := range openAccounts() {
		if row, err := acc.appLockRow(); err == nil && row != nil {
			return row.duration
		}
	}
	return appLockDefaultDuration
}

func appLockEnabled() bool {
	for _, acc := range openAccounts() {
		if row, err := acc.appLockRow(); err == nil && row != nil {
			return true
		}
	}
	return false
}

func anyAppLocked() bool {
	for _, acc := range openAccounts() {
		if acc.appLocked() {
			return true
		}
	}
	return false
}

func appLockTriesLeft() int {
	most := 0
	for _, acc := range openAccounts() {
		if row, err := acc.appLockRow(); err == nil && row != nil && row.tries > most {
			most = row.tries
		}
	}
	return max(appLockMaxTries-most, 0)
}

func appLockStatus() map[string]interface{} {
	return map[string]interface{}{
		"enabled":   appLockEnabled(),
		"locked":    anyAppLocked(),
		"duration":  appLockDuration(),
		"triesLeft": appLockTriesLeft(),
		"maxTries":  appLockMaxTries,
	}
}

// appLockAllowed is what a locked account still answers.
func appLockAllowed(action string) bool {
	switch action {
	case "hello", "app_lock_status", "app_lock_unlock", "app_lock_forgot":
		return true
	}
	return false
}

// appLockEventAllowed is what a locked account still sends the app.
func appLockEventAllowed(evtType string) bool {
	switch evtType {
	case "app_lock_status", "app_lock_result", "app_locked", "needs_login", "account_error", "account_closed":
		return true
	}
	return false
}

type appLockCommand struct {
	Password string `json:"password"`
	Duration int    `json:"duration"`
}

// handleAppLockCommand runs an app lock command. They are for the whole app,
// every account at once, like the lock itself; the answer goes back under
// the account the app sent it for.
func handleAppLockCommand(conn net.Conn, account, action string, raw json.RawMessage) {
	var data appLockCommand
	json.Unmarshal(raw, &data)
	password := []byte(data.Password)
	reply := func(evt string, extra map[string]interface{}) {
		payload := appLockStatus()
		for k, v := range extra {
			payload[k] = v
		}
		sendAccountEvent(conn, account, evt, payload)
	}
	switch action {
	case "app_lock_status":
		reply("app_lock_status", nil)

	case "app_lock_enable":
		if anyAppLocked() || appLockEnabled() {
			reply("app_lock_result", map[string]interface{}{"action": action, "ok": false})
			return
		}
		duration := data.Duration
		if !validAppLockDuration(duration) {
			duration = appLockDefaultDuration
		}
		for _, acc := range openAccounts() {
			if err := acc.lockWith(password, duration); err != nil {
				log.Printf("Account %s: couldn't turn on app lock: %v", acc.logName(), err)
				for _, undo := range openAccounts() {
					undo.removeLock(password)
				}
				reply("app_lock_result", map[string]interface{}{"action": action, "ok": false, "error": err.Error()})
				return
			}
		}
		appLockSession.Lock()
		appLockSession.password = password
		appLockSession.Unlock()
		reply("app_lock_result", map[string]interface{}{"action": action, "ok": true})

	case "app_lock_disable":
		if anyAppLocked() {
			return
		}
		ok := true
		for _, acc := range openAccounts() {
			if err := acc.removeLock(password); err != nil {
				log.Printf("Account %s: couldn't turn off app lock: %v", acc.logName(), err)
				ok = false
				break
			}
		}
		if ok {
			appLockSession.Lock()
			appLockSession.password = nil
			appLockSession.Unlock()
		}
		reply("app_lock_result", map[string]interface{}{"action": action, "ok": ok})

	case "app_lock_duration":
		if anyAppLocked() || !validAppLockDuration(data.Duration) {
			return
		}
		for _, acc := range openAccounts() {
			acc.db.Exec(`UPDATE app_lock SET duration = ?`, data.Duration)
		}
		reply("app_lock_status", nil)

	case "app_lock_lock":
		if !appLockEnabled() {
			return
		}
		appLockSession.Lock()
		appLockSession.password = nil
		appLockSession.Unlock()
		for _, acc := range openAccounts() {
			acc.relock()
		}
		broadcastAppLock("app_locked")

	case "app_lock_unlock":
		if !anyAppLocked() {
			reply("app_lock_result", map[string]interface{}{"action": action, "ok": true})
			return
		}
		if len(password) == 0 {
			reply("app_lock_result", map[string]interface{}{"action": action, "ok": false, "empty": true})
			return
		}
		right := true
		for _, acc := range openAccounts() {
			if !acc.appLocked() {
				continue
			}
			ok, err := acc.unlockWith(password)
			if err != nil {
				log.Printf("Account %s: app lock unlock failed: %v", acc.logName(), err)
			}
			if !ok {
				right = false
				break
			}
		}
		if !right {
			for _, acc := range openAccounts() {
				acc.db.Exec(`UPDATE app_lock SET tries = tries + 1`)
			}
			if appLockTriesLeft() <= 0 {
				appLockLogOut()
				reply("app_lock_result", map[string]interface{}{"action": action, "ok": false, "loggedOut": true})
				return
			}
			reply("app_lock_result", map[string]interface{}{"action": action, "ok": false})
			return
		}
		appLockSession.Lock()
		appLockSession.password = password
		appLockSession.Unlock()
		for _, acc := range openAccounts() {
			acc.db.Exec(`UPDATE app_lock SET tries = 0`)
			if c := acc.wa(); c != nil && c.Store.ID != nil {
				acc.reconnectNow()
			}
		}
		reply("app_lock_result", map[string]interface{}{"action": action, "ok": true})

	case "app_lock_forgot":
		appLockLogOut()
		reply("app_lock_result", map[string]interface{}{"action": action, "ok": true, "loggedOut": true})
	}
}

func validAppLockDuration(seconds int) bool {
	switch seconds {
	case 60, 15 * 60, 60 * 60, 8 * 60 * 60:
		return true
	}
	return false
}

// appLockLogOut is WA Web's way out of a lock without the password: log out.
func appLockLogOut() {
	appLockSession.Lock()
	appLockSession.password = nil
	appLockSession.Unlock()
	for _, acc := range openAccounts() {
		acc.wipeForLogout()
	}
}

func broadcastAppLock(evtType string) {
	for _, acc := range openAccounts() {
		acc.broadcastEvent(evtType, appLockStatus())
	}
}
