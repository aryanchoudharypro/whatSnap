package main

import (
	"encoding/json"
	"errors"
	"log"
	"net"
	"os"
	"path/filepath"
	"sort"
	"sync"
)

// App lock, like WA Web's (Settings > Privacy > App lock): a password that
// whatSnap needs before it shows or syncs anything. It locks every account's
// database key (db_key.go), so a locked account isn't even open: it has no
// connection, no data in memory, and nothing to send the app. Forgetting the
// password, or getting it wrong 10 times (WA Web's AB prop
// web_screen_lock_max_retries), logs out: the accounts start over.

var appLock struct {
	sync.Mutex
	// password is kept while the app is unlocked with the lock on, so
	// accounts added later are locked with it too (WA Web keeps the derived
	// key in memory the same way, cachedPasscodeDerivedKey).
	password []byte
	// pending are the accounts waiting for the password: id -> database.
	pending map[string]string
}

func appLockPassword() []byte {
	appLock.Lock()
	defer appLock.Unlock()
	return appLock.password
}

func setAppLockPassword(p []byte) {
	appLock.Lock()
	appLock.password = p
	appLock.Unlock()
}

func appLockPend(id, dbPath string) {
	appLock.Lock()
	if appLock.pending == nil {
		appLock.pending = map[string]string{}
	}
	appLock.pending[id] = dbPath
	appLock.Unlock()
}

func appLockUnpend(id string) {
	appLock.Lock()
	delete(appLock.pending, id)
	appLock.Unlock()
}

func pendingAccounts() map[string]string {
	appLock.Lock()
	defer appLock.Unlock()
	out := make(map[string]string, len(appLock.pending))
	for id, p := range appLock.pending {
		out[id] = p
	}
	return out
}

// knownAccounts is every account the app has opened, locked or not.
func knownAccounts() map[string]string {
	all := pendingAccounts()
	for _, acc := range openAccounts() {
		all[acc.id] = acc.dbPath
	}
	return all
}

func sortedIDs(m map[string]string) []string {
	ids := make([]string, 0, len(m))
	for id := range m {
		ids = append(ids, id)
	}
	sort.Strings(ids)
	return ids
}

// lockedKeyFiles reads the key files that have the lock on.
func lockedKeyFiles() map[string]*dbKeyFile {
	out := map[string]*dbKeyFile{}
	for _, p := range knownAccounts() {
		if f, err := readKeyFile(p); err == nil && f != nil && f.Lock != nil {
			out[p] = f
		}
	}
	return out
}

func appLockEnabled() bool { return len(lockedKeyFiles()) > 0 }

func appLockDuration() int {
	for _, f := range lockedKeyFiles() {
		if f.Lock.Duration > 0 {
			return f.Lock.Duration
		}
	}
	return appLockDefaultDuration
}

func appLockTriesLeft() int {
	most := 0
	for _, f := range lockedKeyFiles() {
		most = max(most, f.Lock.Tries)
	}
	return max(appLockMaxTries-most, 0)
}

func appLockStatus() map[string]interface{} {
	return map[string]interface{}{
		"enabled":   appLockEnabled(),
		"locked":    len(pendingAccounts()) > 0,
		"duration":  appLockDuration(),
		"triesLeft": appLockTriesLeft(),
		"maxTries":  appLockMaxTries,
	}
}

// broadcastAccountEvent sends an event for an account to every app window,
// whether or not the account is open.
func broadcastAccountEvent(id, evtType string, data interface{}) {
	line := (&Account{id: id}).encodeEvent(evtType, data)
	if line == nil {
		return
	}
	wsMutex.Lock()
	defer wsMutex.Unlock()
	for conn := range wsClients {
		writeWithDeadline(conn, line)
	}
}

type appLockCommand struct {
	Password string `json:"password"`
	Duration int    `json:"duration"`
}

// handleAppLockCommand runs an app lock command, for every account at once;
// the answer goes back under the account the app sent it for.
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
	result := func(ok bool, extra map[string]interface{}) {
		if extra == nil {
			extra = map[string]interface{}{}
		}
		extra["action"] = action
		extra["ok"] = ok
		reply("app_lock_result", extra)
	}
	locked := len(pendingAccounts()) > 0
	switch action {
	case "app_lock_status":
		reply("app_lock_status", nil)

	case "app_lock_enable":
		if locked || appLockEnabled() || len(password) == 0 {
			result(false, nil)
			return
		}
		duration := data.Duration
		if !validAppLockDuration(duration) {
			duration = appLockDefaultDuration
		}
		for _, acc := range openAccounts() {
			if err := lockKeyFile(acc.dbPath, password, duration); err != nil {
				log.Printf("Account %s: couldn't turn on app lock: %v", acc.logName(), err)
				unlockKeyFiles(password)
				result(false, map[string]interface{}{"error": err.Error()})
				return
			}
		}
		setAppLockPassword(password)
		result(true, nil)

	case "app_lock_disable":
		if locked {
			return
		}
		for _, f := range lockedKeyFiles() {
			if _, err := f.Lock.openWithPassword(password); err != nil {
				result(false, nil)
				return
			}
		}
		unlockKeyFiles(password)
		setAppLockPassword(nil)
		result(true, nil)

	case "app_lock_duration":
		if locked || !validAppLockDuration(data.Duration) {
			return
		}
		for p, f := range lockedKeyFiles() {
			f.Lock.Duration = data.Duration
			if err := writeKeyFile(p, f); err != nil {
				log.Printf("Couldn't write %s: %v", keyFilePath(p), err)
			}
		}
		reply("app_lock_status", nil)

	case "app_lock_lock":
		if !appLockEnabled() {
			return
		}
		setAppLockPassword(nil)
		for _, acc := range openAccounts() {
			id, dbPath := acc.id, acc.dbPath
			appLockPend(id, dbPath)
			acc.close()
		}
		status := appLockStatus()
		for _, id := range sortedIDs(pendingAccounts()) {
			broadcastAccountEvent(id, "app_locked", status)
		}

	case "app_lock_unlock":
		pending := pendingAccounts()
		if len(pending) == 0 {
			result(true, nil)
			return
		}
		if len(password) == 0 {
			result(false, map[string]interface{}{"empty": true})
			return
		}
		keys := map[string][]byte{}
		for _, id := range sortedIDs(pending) {
			f, err := readKeyFile(pending[id])
			if err != nil || f == nil || f.Lock == nil {
				continue
			}
			key, err := f.Lock.openWithPassword(password)
			if errors.Is(err, errWrongPassword) {
				addAppLockTry()
				if appLockTriesLeft() <= 0 {
					appLockLogOut()
					result(false, map[string]interface{}{"loggedOut": true})
					return
				}
				result(false, nil)
				return
			}
			if err != nil {
				log.Printf("Account %s: couldn't unlock the database key: %v", id, err)
				result(false, map[string]interface{}{"error": err.Error()})
				return
			}
			keys[id] = key
		}
		setAppLockPassword(password)
		for p, f := range lockedKeyFiles() {
			if f.Lock.Tries != 0 {
				f.Lock.Tries = 0
				writeKeyFile(p, f)
			}
		}
		for _, id := range sortedIDs(pending) {
			p := pending[id]
			key := keys[id]
			if key == nil {
				var err error
				if key, err = accountDBKey(p); err != nil {
					log.Printf("Account %s: couldn't get its database key: %v", id, err)
					continue
				}
			}
			appLockUnpend(id)
			if _, err := openAccount(id, p, key); err != nil {
				log.Printf("Couldn't open account %s after unlocking: %v", id, err)
				sendAccountEvent(conn, id, "account_error", map[string]string{"message": err.Error()})
			}
		}
		result(true, nil)

	case "app_lock_forgot":
		appLockLogOut()
		result(true, map[string]interface{}{"loggedOut": true})
	}
}

// lockKeyFile puts an account's database key under the password.
func lockKeyFile(dbPath string, password []byte, duration int) error {
	f, err := readKeyFile(dbPath)
	if err != nil {
		return err
	}
	if f == nil {
		return errors.New("the database has no key file")
	}
	if f.Lock != nil {
		return nil
	}
	key, err := unprotectForUser(f.Protected)
	if err != nil {
		return err
	}
	lock, err := sealWithPassword(key, password, duration)
	if err != nil {
		return err
	}
	return writeKeyFile(dbPath, &dbKeyFile{Lock: lock})
}

// unlockKeyFiles turns the lock off on every key file the password opens:
// the database key is kept under DPAPI only again.
func unlockKeyFiles(password []byte) {
	for p, f := range lockedKeyFiles() {
		key, err := f.Lock.openWithPassword(password)
		if err != nil {
			continue
		}
		protected, err := protectForUser(key)
		if err != nil {
			log.Printf("Couldn't protect the database key of %s: %v", p, err)
			continue
		}
		if err := writeKeyFile(p, &dbKeyFile{Protected: protected}); err != nil {
			log.Printf("Couldn't write %s: %v", keyFilePath(p), err)
		}
	}
}

func addAppLockTry() {
	for p, f := range lockedKeyFiles() {
		f.Lock.Tries++
		if err := writeKeyFile(p, f); err != nil {
			log.Printf("Couldn't write %s: %v", keyFilePath(p), err)
		}
	}
}

func validAppLockDuration(seconds int) bool {
	switch seconds {
	case 60, 15 * 60, 60 * 60, 8 * 60 * 60:
		return true
	}
	return false
}

// appLockLogOut is WA Web's way out of a lock without the password: log
// out. Every account's database, key and media cache are deleted and the
// account opens again empty, waiting to be linked. The server can't be told
// (the login keys are in the locked database); the phone lists this device
// until it is removed there.
func appLockLogOut() {
	setAppLockPassword(nil)
	all := knownAccounts()
	for _, acc := range openAccounts() {
		acc.close()
	}
	for _, id := range sortedIDs(all) {
		p := all[id]
		removeDBFiles(p)
		if err := os.Remove(keyFilePath(p)); err != nil && !errors.Is(err, os.ErrNotExist) {
			log.Printf("Couldn't remove %s: %v", keyFilePath(p), err)
		}
		if err := os.RemoveAll(filepath.Join(filepath.Dir(p), "media_cache")); err != nil {
			log.Printf("Couldn't remove the media cache of %s: %v", id, err)
		}
		appLockUnpend(id)
		key, err := accountDBKey(p)
		if err != nil {
			log.Printf("Account %s: couldn't make a new database key: %v", id, err)
			continue
		}
		acc, err := openAccount(id, p, key)
		if err != nil {
			log.Printf("Couldn't reopen account %s after logging out: %v", id, err)
			continue
		}
		acc.broadcastEvent("needs_login", map[string]string{"reason": "app_lock"})
	}
}
