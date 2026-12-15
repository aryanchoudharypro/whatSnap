package main

import (
	"bytes"
	"crypto/aes"
	"crypto/cipher"
	"crypto/pbkdf2"
	"crypto/rand"
	"crypto/sha256"
	"encoding/hex"
	"encoding/json"
	"errors"
	"fmt"
	"log"
	"os"
	"unsafe"

	"golang.org/x/sys/windows"
)

// Each account's database is encrypted as a whole with a random 256-bit key
// (the "adiantum" VFS: pages, WAL and journals). WA Web encrypts its stored
// messages too, with a key it can only rebuild from a value kept with its
// login keys, which the app lock locks with the password
// (WAWebDbEncryptionKey, WebEncKeySalt).
//
// The key lives in session.db.key beside the database:
//   - app lock off: protected with Windows DPAPI for the signed-in user;
//   - app lock on: also sealed with AES-GCM under a key made from the
//     password (PBKDF2-SHA256, 600,000 rounds, as WA Web).
//
// So without the password the database can't be opened at all, and taking
// the key file away leaves only a database nobody can read: whatSnap then
// starts that account over, logged out.

var errAppLocked = errors.New("app lock is on")
var errWrongPassword = errors.New("wrong app lock password")

const (
	appLockIterations = 600000
	appLockMaxTries   = 10
	// WA Web's default auto-lock time (WAWebScreenLockTimerOptions).
	appLockDefaultDuration = 15 * 60
)

type dbKeyFile struct {
	Version int `json:"v"`
	// Protected is the database key under DPAPI, while the app lock is off.
	Protected []byte     `json:"protected,omitempty"`
	Lock      *dbKeyLock `json:"lock,omitempty"`
}

type dbKeyLock struct {
	Salt       []byte `json:"salt"`
	Iterations int    `json:"iterations"`
	Nonce      []byte `json:"nonce"`
	// Sealed is DPAPI(AES-GCM(password key, database key)).
	Sealed   []byte `json:"sealed"`
	Tries    int    `json:"tries"`
	Duration int    `json:"duration"`
}

func keyFilePath(dbPath string) string { return dbPath + ".key" }

func readKeyFile(dbPath string) (*dbKeyFile, error) {
	raw, err := os.ReadFile(keyFilePath(dbPath))
	if errors.Is(err, os.ErrNotExist) {
		return nil, nil
	}
	if err != nil {
		return nil, err
	}
	var f dbKeyFile
	if err := json.Unmarshal(raw, &f); err != nil {
		return nil, fmt.Errorf("damaged key file: %w", err)
	}
	return &f, nil
}

func writeKeyFile(dbPath string, f *dbKeyFile) error {
	f.Version = 1
	raw, err := json.Marshal(f)
	if err != nil {
		return err
	}
	tmp := keyFilePath(dbPath) + ".tmp"
	if err := os.WriteFile(tmp, raw, 0o600); err != nil {
		return err
	}
	return os.Rename(tmp, keyFilePath(dbPath))
}

func dpapiProtect(data []byte) ([]byte, error) {
	in := windows.DataBlob{Size: uint32(len(data)), Data: &data[0]}
	var out windows.DataBlob
	if err := windows.CryptProtectData(&in, nil, nil, 0, nil, windows.CRYPTPROTECT_UI_FORBIDDEN, &out); err != nil {
		return nil, err
	}
	defer windows.LocalFree(windows.Handle(unsafe.Pointer(out.Data)))
	return bytes.Clone(unsafe.Slice(out.Data, out.Size)), nil
}

func dpapiUnprotect(data []byte) ([]byte, error) {
	if len(data) == 0 {
		return nil, errors.New("empty protected key")
	}
	in := windows.DataBlob{Size: uint32(len(data)), Data: &data[0]}
	var out windows.DataBlob
	if err := windows.CryptUnprotectData(&in, nil, nil, 0, nil, windows.CRYPTPROTECT_UI_FORBIDDEN, &out); err != nil {
		return nil, err
	}
	defer windows.LocalFree(windows.Handle(unsafe.Pointer(out.Data)))
	return bytes.Clone(unsafe.Slice(out.Data, out.Size)), nil
}

func passwordGCM(password, salt []byte, iterations int) (cipher.AEAD, error) {
	key, err := pbkdf2.Key(sha256.New, string(password), salt, iterations, 32)
	if err != nil {
		return nil, err
	}
	block, err := aes.NewCipher(key)
	if err != nil {
		return nil, err
	}
	return cipher.NewGCM(block)
}

// sealWithPassword makes the locked form of a database key.
func sealWithPassword(dbKey, password []byte, duration int) (*dbKeyLock, error) {
	salt := make([]byte, 32)
	nonce := make([]byte, 12)
	if _, err := rand.Read(salt); err != nil {
		return nil, err
	}
	if _, err := rand.Read(nonce); err != nil {
		return nil, err
	}
	gcm, err := passwordGCM(password, salt, appLockIterations)
	if err != nil {
		return nil, err
	}
	sealed, err := dpapiProtect(gcm.Seal(nil, nonce, dbKey, nil))
	if err != nil {
		return nil, err
	}
	return &dbKeyLock{Salt: salt, Iterations: appLockIterations, Nonce: nonce, Sealed: sealed, Duration: duration}, nil
}

// openWithPassword gets the database key out of its locked form;
// errWrongPassword when the password doesn't open it.
func (l *dbKeyLock) openWithPassword(password []byte) ([]byte, error) {
	inner, err := dpapiUnprotect(l.Sealed)
	if err != nil {
		return nil, err
	}
	gcm, err := passwordGCM(password, l.Salt, l.Iterations)
	if err != nil {
		return nil, err
	}
	key, err := gcm.Open(nil, l.Nonce, inner, nil)
	if err != nil {
		return nil, errWrongPassword
	}
	return key, nil
}

var sqlitePlainHeader = []byte("SQLite format 3\x00")

// dbIsPlain tells an unencrypted SQLite file from an encrypted one.
func dbIsPlain(dbPath string) (exists, plain bool) {
	f, err := os.Open(dbPath)
	if err != nil {
		return false, false
	}
	defer f.Close()
	head := make([]byte, len(sqlitePlainHeader))
	n, _ := f.Read(head)
	if n == 0 {
		return true, true
	}
	return true, n == len(head) && bytes.Equal(head, sqlitePlainHeader)
}

func removeDBFiles(dbPath string) {
	for _, p := range []string{dbPath, dbPath + "-wal", dbPath + "-shm", dbPath + "-journal"} {
		if err := os.Remove(p); err != nil && !errors.Is(err, os.ErrNotExist) {
			log.Printf("Couldn't remove %s: %v", p, err)
		}
	}
}

// encryptExistingDB rewrites an unencrypted database (from before database
// encryption) into an encrypted one with the given key, then swaps it in.
func encryptExistingDB(dbPath string, key []byte) error {
	plain, err := openSQLite(dbPath, nil)
	if err != nil {
		return err
	}
	defer plain.Close()
	plain.Exec("PRAGMA wal_checkpoint(TRUNCATE)")
	tmp := dbPath + ".encrypting"
	removeDBFiles(tmp)
	target := "file:" + tmp + "?vfs=adiantum&hexkey=" + hex.EncodeToString(key)
	if _, err := plain.Exec(`VACUUM INTO ?`, target); err != nil {
		removeDBFiles(tmp)
		return fmt.Errorf("encrypting the database: %w", err)
	}
	plain.Close()
	removeDBFiles(dbPath)
	if err := os.Rename(tmp, dbPath); err != nil {
		return err
	}
	removeDBFiles(tmp)
	return nil
}

// checkDBKey makes sure the key opens the database, so a key that doesn't
// fit is found before whatsmeow's store is opened over it.
func checkDBKey(dbPath string, key []byte) error {
	db, err := openSQLite(dbPath, key)
	if err != nil {
		return err
	}
	defer db.Close()
	var n int
	return db.QueryRow(`SELECT count(*) FROM sqlite_master`).Scan(&n)
}

// accountDBKey returns the key to open an account's database, making one
// (and encrypting a database from before) where there is none yet.
// errAppLocked when the app lock is on and the app hasn't been unlocked.
func accountDBKey(dbPath string) ([]byte, error) {
	f, err := readKeyFile(dbPath)
	if err != nil {
		return nil, err
	}
	exists, plain := dbIsPlain(dbPath)
	if f == nil {
		if exists && !plain {
			// Encrypted, but its key is gone: nothing can read it. Start the
			// account over, logged out, like a forgotten app lock password.
			log.Printf("Database %s is encrypted and its key file is missing; starting it over", dbPath)
			removeDBFiles(dbPath)
			exists = false
		}
		key := make([]byte, 32)
		if _, err := rand.Read(key); err != nil {
			return nil, err
		}
		protected, err := dpapiProtect(key)
		if err != nil {
			return nil, err
		}
		nf := &dbKeyFile{Protected: protected}
		if password := appLockPassword(); password != nil {
			if nf.Lock, err = sealWithPassword(key, password, appLockDuration()); err != nil {
				return nil, err
			}
			nf.Protected = nil
		}
		// The key file goes first: a crash before the database is encrypted
		// leaves a plain database and its key, which the next start finishes.
		if err := writeKeyFile(dbPath, nf); err != nil {
			return nil, err
		}
		if exists && plain {
			if err := encryptExistingDB(dbPath, key); err != nil {
				return nil, err
			}
			log.Printf("Encrypted database %s", dbPath)
		}
		return key, nil
	}
	var key []byte
	switch {
	case f.Lock != nil:
		password := appLockPassword()
		if password == nil {
			return nil, errAppLocked
		}
		if key, err = f.Lock.openWithPassword(password); err != nil {
			return nil, err
		}
	default:
		if key, err = dpapiUnprotect(f.Protected); err != nil {
			return nil, fmt.Errorf("unprotecting the database key: %w", err)
		}
	}
	if exists && plain {
		if err := encryptExistingDB(dbPath, key); err != nil {
			return nil, err
		}
	}
	if exists {
		if err := checkDBKey(dbPath, key); err != nil {
			return nil, fmt.Errorf("the database key doesn't open the database: %w", err)
		}
	}
	return key, nil
}
