package main

import (
	"context"
	"log"
	"sync"
	"time"

	"go.mau.fi/whatsmeow/types"
)

// Which businesses can be called, as WA Web decides it
// (WAWebShouldShowCallButtons, WAWebVoipCapiBusinessCalling): an ordinary
// business app account is called like anyone else, but a Cloud API
// ("enterprise", certificate issuer ent:wa) business only offers calls when
// the server turns on cloud_api_calling_alpha_ui_enabled (>= 2) and its
// profile's business_calling says calls are on, the call icon isn't hidden
// and the user's country is allowed. Video also needs video_calling.

const (
	flagCloudAPICallingUI     = 4067 // cloud_api_calling_alpha_ui_enabled
	cloudAPICallingUIMinLevel = 2
	callIconHiddenBit         = 4
	cloudAPIIssuer            = "ent:wa"
	businessAppIssuer         = "smb:wa"
)

type businessCallingProfile struct {
	fetched   bool
	voice     bool
	video     bool
	countries []string
}

type businessCallingCache struct {
	sync.Mutex
	profiles map[string]*businessCallingProfile
}

// businessCallLimits is what the chat list tells the UI about calling one
// chat.
type businessCallLimits struct {
	noCalls      bool
	noVideoCalls bool
	countries    []string
}

// recordBusinessKind notes whether a business is a Cloud API one, from the
// verified name certificate on its messages or its usync answer.
func (acc *Account) recordBusinessKind(jid types.JID, vn *types.VerifiedName) {
	if vn == nil || vn.Details == nil {
		return
	}
	var cloudAPI int
	switch vn.Details.GetIssuer() {
	case cloudAPIIssuer:
		cloudAPI = 1
	case businessAppIssuer:
		cloudAPI = 0
	default:
		return
	}
	key := jid.ToNonAD().String()
	res, err := acc.db.Exec(`INSERT INTO contacts_cache (jid, name, phone, is_business, biz_cloud_api, updated_at) VALUES (?, '', '', 1, ?, ?)
		ON CONFLICT(jid) DO UPDATE SET is_business = 1, biz_cloud_api = excluded.biz_cloud_api
		WHERE contacts_cache.biz_cloud_api IS NOT excluded.biz_cloud_api OR COALESCE(contacts_cache.is_business, 0) = 0`,
		key, cloudAPI, time.Now().Unix())
	if err != nil {
		return
	}
	if n, _ := res.RowsAffected(); n > 0 {
		acc.knownBusinesses.Store(key, true)
		acc.broadcastChats()
	}
}

// lookUpBusinessKinds asks once per run whether each business chat whose
// kind isn't known yet is a Cloud API business, so its call buttons can be
// left out like WA Web does.
func (acc *Account) lookUpBusinessKinds() {
	cli := acc.wa()
	if cli == nil || cli.Store == nil || cli.Store.ID == nil {
		return
	}
	rows, err := acc.db.Query(`SELECT jid FROM contacts_cache WHERE COALESCE(is_business, 0) = 1 AND biz_cloud_api IS NULL`)
	if err != nil {
		return
	}
	var keys []types.JID
	for rows.Next() {
		var s string
		if rows.Scan(&s) != nil {
			continue
		}
		if _, asked := acc.businessKindLookups.LoadOrStore(s, true); asked {
			continue
		}
		if j, err := types.ParseJID(s); err == nil && (j.Server == types.DefaultUserServer || j.Server == types.HiddenUserServer) {
			keys = append(keys, j)
		}
	}
	rows.Close()
	// usync is asked by phone number; a LID chat is asked about through its
	// number and recorded under the LID it is stored as.
	byQuery := map[types.JID][]types.JID{}
	var query []types.JID
	for _, key := range keys {
		q := key
		if key.Server == types.HiddenUserServer && cli.Store.LIDs != nil {
			if pn, err := cli.Store.LIDs.GetPNForLID(context.Background(), key); err == nil && !pn.IsEmpty() {
				q = pn.ToNonAD()
			}
		}
		if _, seen := byQuery[q]; !seen {
			query = append(query, q)
		}
		byQuery[q] = append(byQuery[q], key)
	}
	cloudAPI := 0
	for start := 0; start < len(query); start += 50 {
		batch := query[start:min(start+50, len(query))]
		info, err := cli.GetUserInfo(context.Background(), batch)
		if err != nil {
			log.Printf("Business kinds: lookup of %d businesses failed: %v", len(batch), err)
			for _, q := range batch {
				for _, key := range byQuery[q] {
					acc.businessKindLookups.Delete(key.String())
				}
			}
			continue
		}
		for q, ui := range info {
			if ui.VerifiedName == nil {
				continue
			}
			if ui.VerifiedName.Details.GetIssuer() == cloudAPIIssuer {
				cloudAPI++
			}
			for _, key := range byQuery[q.ToNonAD()] {
				acc.recordBusinessKind(key, ui.VerifiedName)
			}
		}
	}
	if len(query) > 0 {
		log.Printf("Business kinds: asked about %d businesses, %d are Cloud API businesses", len(query), cloudAPI)
	}
}

func (acc *Account) cloudAPIBusinessJIDs() map[string]bool {
	jids := map[string]bool{}
	rows, err := acc.db.Query(`SELECT jid FROM contacts_cache WHERE COALESCE(biz_cloud_api, 0) = 1`)
	if err != nil {
		return jids
	}
	defer rows.Close()
	for rows.Next() {
		var jid string
		if rows.Scan(&jid) == nil {
			jids[jid] = true
		}
	}
	return jids
}

// callLimits says whether a person's chat can be called. Only Cloud API
// businesses are limited; for one whose profile isn't fetched yet calls stay
// off until it arrives, as WA Web shows none without the profile.
func (acc *Account) callLimits(jid types.JID, cloudAPI map[string]bool) businessCallLimits {
	if !acc.isBusinessChat(jid, cloudAPI) {
		return businessCallLimits{}
	}
	if acc.serverFlagInt(flagCloudAPICallingUI, 0) < cloudAPICallingUIMinLevel {
		return businessCallLimits{noCalls: true}
	}
	key := jid.ToNonAD()
	if key.Server == types.HiddenUserServer {
		if cli := acc.wa(); cli != nil && cli.Store != nil && cli.Store.LIDs != nil {
			if pn, err := cli.Store.LIDs.GetPNForLID(context.Background(), key); err == nil && !pn.IsEmpty() {
				key = pn.ToNonAD()
			}
		}
	}
	acc.businessCalling.Lock()
	if acc.businessCalling.profiles == nil {
		acc.businessCalling.profiles = map[string]*businessCallingProfile{}
	}
	p, ok := acc.businessCalling.profiles[key.String()]
	if !ok {
		p = &businessCallingProfile{}
		acc.businessCalling.profiles[key.String()] = p
		go acc.fetchBusinessCalling(key)
	}
	limits := businessCallLimits{noCalls: !p.voice, noVideoCalls: !p.video, countries: p.countries}
	acc.businessCalling.Unlock()
	return limits
}

func (acc *Account) fetchBusinessCalling(jid types.JID) {
	cli := acc.wa()
	if cli == nil {
		acc.forgetBusinessCalling(jid)
		return
	}
	profile, err := cli.GetBusinessProfile(context.Background(), jid)
	if err != nil {
		log.Printf("Business calling: profile of %s failed: %v", jid, err)
		acc.forgetBusinessCalling(jid)
		return
	}
	var p businessCallingProfile
	p.fetched = true
	if c := profile.Calling; c != nil && c.Enabled && (c.CallIconVisibility/callIconHiddenBit)%2 == 0 {
		p.voice = true
		p.video = c.VideoEnabled
		p.countries = c.LimitToCountries
	}
	acc.businessCalling.Lock()
	acc.businessCalling.profiles[jid.String()] = &p
	acc.businessCalling.Unlock()
	if p.voice {
		acc.broadcastChats()
	}
}

// forgetBusinessCalling lets a failed profile fetch be tried again on the
// next chat list update, a minute on.
func (acc *Account) forgetBusinessCalling(jid types.JID) {
	time.AfterFunc(time.Minute, func() {
		acc.businessCalling.Lock()
		if p := acc.businessCalling.profiles[jid.String()]; p != nil && !p.fetched {
			delete(acc.businessCalling.profiles, jid.String())
		}
		acc.businessCalling.Unlock()
	})
}
