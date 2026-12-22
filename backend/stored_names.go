package main

import (
	"database/sql"
	"strings"
)

// storedNames are the contacts and chat names as they are in the database,
// to leave out writes that would change nothing. When something could not be
// read, nothing counts as right, so everything is written as before.
type storedNames struct {
	ok       bool
	contacts map[string]storedContact
	chats    map[string]sql.NullString
}

type storedContact struct {
	name, phone sql.NullString
	isBusiness  sql.NullInt64
}

func (acc *Account) storedContactNames() storedNames {
	s := storedNames{contacts: map[string]storedContact{}, chats: map[string]sql.NullString{}}
	rows, err := acc.db.Query(`SELECT jid, name, phone, is_business FROM contacts_cache`)
	if err != nil {
		return s
	}
	defer rows.Close()
	for rows.Next() {
		var jid string
		var c storedContact
		if rows.Scan(&jid, &c.name, &c.phone, &c.isBusiness) != nil {
			return s
		}
		s.contacts[jid] = c
	}
	chats, err := acc.db.Query(`SELECT jid, name FROM chats`)
	if err != nil {
		return s
	}
	defer chats.Close()
	for chats.Next() {
		var jid string
		var name sql.NullString
		if chats.Scan(&jid, &name) != nil {
			return s
		}
		s.chats[jid] = name
	}
	s.ok = rows.Err() == nil && chats.Err() == nil
	return s
}

func (s storedNames) mayHaveContact(jid string) bool {
	_, has := s.contacts[jid]
	return has || !s.ok
}

// contactIsRight reports whether upsertContactCacheRowWith would leave the
// contact as it is. It has to follow the same rules.
func (s storedNames) contactIsRight(jid, name, phone string, isBusiness bool) bool {
	if name == "" && phone == "" {
		return true // never written
	}
	old, has := s.contacts[jid]
	if !s.ok || !has || !old.name.Valid || !old.phone.Valid || !old.isBusiness.Valid {
		return false
	}
	real := func(n string) bool { return n != "" && !strings.HasPrefix(n, "+") }
	return (name == old.name.String || !real(name) && real(old.name.String)) &&
		(phone == "" || phone == old.phone.String) &&
		(!isBusiness || old.isBusiness.Int64 >= 1)
}

// chatNameIsRight does the same for the chat's own name: only a real name
// replaces one that is there.
func (s storedNames) chatNameIsRight(jid, name string, realName bool) bool {
	old, has := s.chats[jid]
	switch {
	case !s.ok:
		return false
	case !has:
		return true // no chat with them
	case realName:
		return old.Valid && old.String == name
	}
	return name == "" || old.Valid && old.String != ""
}
