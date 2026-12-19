package main

import (
	"errors"
	"log"
	"time"

	"github.com/ncruces/go-sqlite3"
)

// writePatience is how long a write that must not be lost keeps trying while
// something else holds the database, after SQLite's own busy timeout.
var writePatience = 2 * time.Minute

// patiently runs a write again for as long as the database is locked. Giving
// up after one busy timeout loses the data: a message that isn't stored is
// not sent again once its receipt has gone out.
func (acc *Account) patiently(write func() error) error {
	start := time.Now()
	for {
		err := write()
		if !errors.Is(err, sqlite3.BUSY) || time.Since(start) >= writePatience {
			return err
		}
		log.Printf("The database has been locked for %s; trying again", time.Since(start).Round(time.Millisecond))
		select {
		case <-acc.ctx.Done():
			return err
		case <-time.After(50 * time.Millisecond):
		}
	}
}

// writeTogether runs writes that must all be stored or none of them. Like a
// writeBatch closure, write may only run SQL on the executor it's given.
func (acc *Account) writeTogether(write func(tx sqlExecer) error) error {
	return acc.patiently(func() error {
		tx, err := acc.beginStmtTx()
		if err != nil {
			return err
		}
		if err := write(tx); err != nil {
			tx.tx.Rollback()
			return err
		}
		return tx.tx.Commit()
	})
}
