// Package appd is the SDK for components written in Go.
//
// A component is one WebAssembly module with one function of its own and five of the host's; what
// it is asked and what it answers are JSON. This package wraps that in ordinary functions, the
// same ones the Rust and Kotlin SDKs have.
//
//	package main
//
//	import appd "github.com/nimbusxr/appd/sdk/go"
//
//	func init() { appd.Handle(handle) }
//	func main() {}
//
//	func handle(r *appd.Request) (any, error) {
//		switch r.Target() {
//		case "Hello":
//			return appd.OK(map[string]any{"hello": r.HTTP().Param("name")})
//		}
//		return appd.Unknown(r)
//	}
//
// Two things to know. The clock is the request's: it stands still while a component computes.
// And do not let the order of a map decide what a component does: Go changes it from one run to
// the next, and a request that is run again, after a crash say, has to take the same course.
package appd

import (
	"bytes"
	"encoding/base64"
	"encoding/json"
	"errors"
	"fmt"
	"reflect"
	"slices"
	"strconv"
	"strings"
)

// Error is a refusal or a failure. All of it travels across components, and reaches whoever asked a
// route: the status becomes the HTTP status there. Zero: it has none.
type Error struct {
	// What went wrong, in words for whoever asked; and the status it was refused with.
	Message string `json:"message"`
	Status  int    `json:"status,omitempty"`
	// Which parts of what was sent are wrong, and why (At); and the reason as a word (Why).
	Fields map[string]string `json:"fields,omitempty"`
	Reason string            `json:"why,omitempty"`
}

func (e *Error) Error() string { return e.Message }

// Refuse is an error with a status: return nil, appd.Refuse(409, "Ada has it"). It can say more, if its
// status is one of 400 to 499:
//
//	return nil, appd.Refuse(422, "That does not work").At("due", "Not before today").Why("too-soon")
//
// Whoever asked is told, a person's app or another component, and a component that returns the error it
// got hands on all of it (Rename). In all it is at most 64 KB.
func Refuse(status int, format string, with ...any) *Error {
	return &Error{Message: fmt.Sprintf(format, with...), Status: status}
}

// At is the same refusal, and says which part of what was sent is wrong, and why, so that an app can show
// the reason where it belongs. The name is the one in the request's body; for what is inside something,
// "reader.email" or "copies.0". Once for each part.
func (e *Error) At(part, reason string) *Error {
	more := *e
	more.Fields = map[string]string{}
	for part, reason := range e.Fields {
		more.Fields[part] = reason
	}
	more.Fields[part] = reason
	return &more
}

// Why is the same refusal, with its reason as a word, "too-soon", so that an app can offer something else
// without reading the text.
func (e *Error) Why(word string) *Error {
	more := *e
	more.Reason = word
	return &more
}

// Rename is the same error, and what was wrong with one part is said of another: the names in a refusal are
// those of whoever refused, and the request in between may call them otherwise. What is inside a part goes
// along: with "reader" as "borrower", "reader.email" is "borrower.email". Any other error stays as it is.
//
//	loan, err := appd.Call[Loan]("lending", "extend", id, until)
//	if err != nil {
//		return nil, appd.Rename(err, "due", "until")
//	}
func Rename(err error, part, to string) error {
	var e *Error
	if !errors.As(err, &e) {
		return err
	}
	more := *e
	more.Message, more.Fields = err.Error(), map[string]string{}
	for name, reason := range e.Fields {
		if inside, is := strings.CutPrefix(name, part); is && (inside == "" || inside[0] == '.') {
			name = to + inside
		}
		more.Fields[name] = reason
	}
	return &more
}

// StatusOf is the status an error carries; zero when it has none.
func StatusOf(err error) int {
	var e *Error
	if errors.As(err, &e) {
		return e.Status
	}
	return 0
}

// Offline says whether an error is the host saying that what was asked for is out of reach: the
// component runs on a device or a machine that is cut off, and what it called does not run there.
// Whoever asked decides what that means.
func Offline(err error) bool {
	return StatusOf(err) == 503 && strings.HasPrefix(err.Error(), "offline:")
}

// MaybeDone says whether an error is the host saying that a system outside was asked to do something, did
// not answer, and nobody knows whether it did it (Outside). It may be done, so nobody asks again by
// themselves: whoever asked is told, and can look.
func MaybeDone(err error) bool {
	return StatusOf(err) == 504 && strings.HasPrefix(err.Error(), "unknown:")
}

// Found is what a call found, and whether it is there for whoever asks: it may not exist, they
// may not see it, or it does not run here and cannot be reached. Any other failure stays an error.
//
//	book, there, err := appd.Found(appd.Call[Book]("catalog", "get", id))
func Found[T any](value T, err error) (T, bool, error) {
	if status := StatusOf(err); err != nil && (status == 403 || status == 404 || Offline(err)) {
		var none T
		return none, false, nil
	}
	return value, err == nil, err
}

// told: an error as the host tells it, with its status in front of its words, "[409] Ada has it".
func told(e *Error) error {
	if text := e.Message; len(text) > 6 && text[0] == '[' && text[4] == ']' && text[5] == ' ' {
		if status, err := strconv.Atoi(text[1:4]); err == nil {
			e.Message, e.Status = text[6:], status
		}
	}
	return e
}

// Request is what the component is being asked to do.
type Request struct {
	// "call", "activate" or "entity".
	Kind string `json:"kind"`
	// For "call" and "activate": which of the component's entrypoints is addressed.
	Entrypoint string `json:"entrypoint"`
	// For "entity": the kind of entity, and its id.
	Entity string `json:"entity"`
	ID     string `json:"id"`
	// Which operation is asked for, and what it is given.
	Method string            `json:"method"`
	Args   []json.RawMessage `json:"args"`
}

// Target is what is addressed, for a switch: "activate", "Catalog" for a call to an entrypoint,
// "entity:loan" for an operation on an entity. Method says which operation.
func (r *Request) Target() string {
	switch r.Kind {
	case "activate":
		return "activate"
	case "entity":
		return "entity:" + r.Entity
	}
	return r.Entrypoint
}

// Arg reads one of the arguments into something: a pointer, as json.Unmarshal takes it. One that
// was not given, or does not fit, leaves it as it was.
func (r *Request) Arg(index int, into any) {
	if index < len(r.Args) {
		_ = json.Unmarshal(r.Args[index], into)
	}
}

// Arg is one of a request's arguments, as a T.
func Arg[T any](r *Request, index int) (value T) {
	r.Arg(index, &value)
	return
}

// HTTP is, for the handler of a route, the request it received.
type HTTP struct {
	// Its method, and its address under the component's scope.
	Method string `json:"method"`
	Path   string `json:"path"`
	// What stood in the address where the route has a name: "book" in "/loans/:book".
	Params map[string]string `json:"params"`
	// For a route that ends in "*": what is under its address, part by part. A name may have a "/" in it, so do not
	// take Param("*") apart, which is the same in one piece.
	Under []string `json:"under"`
	// What followed the question mark.
	Query map[string]any `json:"query"`
	// What was sent with it, as JSON.
	Body json.RawMessage `json:"body"`
	// What the body is, as its `content-type` header said; empty when it did not.
	ContentType string `json:"type"`
	// The forms of answer the asker takes, as its `accept` header said; empty when it did not.
	Accept string `json:"accept"`
	// Where an answer goes on (GoingOn) and this is asked again for the rest of it: up to where they
	// were told. Empty the first time.
	Follows string `json:"follows"`
}

// HTTP is the request that a route received, for its handler.
func (r *Request) HTTP() HTTP {
	h := Arg[HTTP](r, 0)
	if h.Under == nil { // A host from before it said this has only the one text.
		h.Under = strings.FieldsFunc(h.Param("*"), func(c rune) bool { return c == '/' })
	}
	return h
}

// Param is one of Params; empty when the route has no such name.
func (h HTTP) Param(name string) string { return h.Params[name] }

// Read reads the body into something. What does not fit is refused with 422, which the handler
// can return as it is.
func (h HTTP) Read(into any) error {
	if len(h.Body) == 0 {
		return nil
	}
	if err := json.Unmarshal(h.Body, into); err != nil {
		return Refuse(422, "this is not what was asked for: %v", err)
	}
	return nil
}

// Text is a text that has to be in the body under this name. Whoever leaves it out, or sends something else
// there, is refused with 422 and told which it is (Error.At); the handler can return the error as it is.
func (h HTTP) Text(name string) (text string, err error) {
	err = h.needs(name, "text", "This has to be text", &text)
	return
}

// Int is the same of a whole number. Whoever typed "three" or "1,000", which is a thousand to one person and one to another, is
// told how to write it.
func (h HTTP) Int(name string) (number int64, err error) {
	err = h.needs(name, "a whole number", "Write a whole number in digits only, like 1000", &number)
	return
}

func (h HTTP) needs(name, what, say string, into any) error {
	var all map[string]json.RawMessage
	_ = json.Unmarshal(h.Body, &all)
	switch string(all[name]) {
	case "", "null", `""`:
		return Refuse(422, "%q is missing", name).At(name, "This is missing")
	}
	if json.Unmarshal(all[name], into) != nil {
		return Refuse(422, "%q has to be %s", name, what).At(name, say)
	}
	return nil
}

// WantsPage says whether a browser asked, to show a person a page. Anything else that asks is
// answered with data. So one address is a page and what the page is made of.
func (h HTTP) WantsPage() bool {
	for _, form := range strings.Split(h.Accept, ",") {
		kind, _, _ := strings.Cut(form, ";")
		if strings.EqualFold(strings.TrimSpace(kind), "text/html") {
			return true
		}
	}
	return false
}

// Condition is one this component answers: does it hold for whoever is asking, on the device they
// ask from? Another component named it in its manifest (`when`, `embed`), and is not run, or not
// embedded, unless this one says yes.
type Condition struct {
	// The name this component provides it under.
	Name string `json:"condition"`
	// The scope it is asked for: not always the one this component is installed in.
	Scope string `json:"scope"`
	// The session of whoever asks, and their id, as the scope's identity component said it.
	Session string `json:"session"`
	Subject string `json:"subject"`
	// The device they ask from, if it carries the application.
	Device *Device `json:"device"`
}

// Device is the one somebody asks from.
type Device struct {
	// Its public key: no other device has it.
	Key string `json:"key"`
	// What the operator called it, if they registered it.
	Name string `json:"name"`
	// Whether the operator registered it.
	Registered bool `json:"registered"`
}

// Condition is what is asked, for whoever answers one.
func (r *Request) Condition() Condition { return Arg[Condition](r, 0) }

// Holds answers a condition. Anything else, an error included, is a no.
func Holds(yes bool) (any, error) { return yes, nil }

// Response is what a route answers.
type Response struct {
	// Its status, and one of three: JSON (Body); a page (HTML); or a Text of some Type, and how long
	// a client may keep it (Cache).
	Status int    `json:"status"`
	Body   any    `json:"body,omitempty"`
	HTML   string `json:"html,omitempty"`
	Type   string `json:"type,omitempty"`
	Text   string `json:"text,omitempty"`
	Cache  string `json:"cache,omitempty"`
}

// OK is a 200 answer with a JSON body.
func OK(body any) (any, error) { return Respond(200, body) }

// Created is a 201 answer with a JSON body: something is there now that was not.
func Created(body any) (any, error) { return Respond(201, body) }

// Respond is an answer with another status, and a JSON body.
func Respond(status int, body any) (any, error) { return Response{Status: status, Body: body}, nil }

// Page is for whoever opens this address in a browser (WantsPage): something to print, say. It is
// shown, and no script in it is run (ADR 94): what draws an application is its web app.
func Page(html string) (any, error) { return Response{Status: 200, HTML: html}, nil }

// Text is a 200 answer that is text of some other kind: a stylesheet, a script, an image drawn as
// SVG. `keep` says how long a client may keep it, as a `cache-control` value.
func Text(kind, text, keep string) (any, error) {
	return Response{Status: 200, Type: kind, Text: text, Cache: keep}, nil
}

// GoingOn is an answer that goes on: whoever asked stays, and this component is asked the same again,
// with Follows in the request, as soon as something has changed that it went by. What it answers then,
// which may be nothing (empty), is sent after this. `kind` is what the text is ("application/json" for
// lines of JSON), and `follows` up to where they were told, in 4 KB at most. It ends after half an hour,
// and when a device loses its connection or has it back: whoever wants more asks again.
func GoingOn(kind, text, follows string) (any, error) {
	return map[string]any{"status": 200, "type": kind, "text": text, "follows": follows}, nil
}

// Unknown is the answer to a request a component has no handler for.
func Unknown(r *Request) (any, error) {
	what := r.Entrypoint
	if r.Kind == "entity" {
		what = r.Entity
	}
	return nil, Refuse(404, "no %s %s.%s", r.Kind, what, r.Method)
}

var handler = Unknown

// Handle says what handles every request addressed to the component: call it from init().
func Handle(with func(*Request) (any, error)) { handler = with }

func answer(in []byte) []byte {
	var r Request
	var said struct {
		OK    any    `json:"ok"`
		Error *Error `json:"error,omitempty"`
	}
	err := json.Unmarshal(in, &r)
	if err == nil {
		said.OK, err = handler(&r)
	}
	out := []byte(nil)
	if err == nil {
		out, err = written(said)
	}
	if err != nil {
		var e *Error
		if !errors.As(err, &e) {
			e = &Error{Message: err.Error()}
		}
		out, _ = written(map[string]any{"error": Error{err.Error(), e.Status, e.Fields, e.Reason}})
	}
	return out
}

// written: JSON as it is, with nothing in it changed for the sake of a page it might be put in.
func written(value any) ([]byte, error) {
	var out bytes.Buffer
	to := json.NewEncoder(&out)
	to.SetEscapeHTML(false)
	err := to.Encode(value)
	return out.Bytes(), err
}

type ask = map[string]any

// To sends one request to the host. Every other function here is a wrapper around it.
func To[T any](question map[string]any) (value T, err error) {
	q, err := written(question)
	if err != nil {
		return value, err
	}
	return heard[T](exchange(q))
}

// heard is what the host answered, or why it did not.
func heard[T any](answer []byte) (value T, err error) {
	var said struct {
		OK    json.RawMessage `json:"ok"`
		Error *Error          `json:"error"`
	}
	if err = json.Unmarshal(answer, &said); err != nil {
		return value, err
	}
	if said.Error != nil {
		return value, told(said.Error)
	}
	if len(said.OK) > 0 {
		err = json.Unmarshal(said.OK, &value)
	}
	return value, err
}

func tell(question ask) error {
	_, err := To[json.RawMessage](question)
	return err
}

// listed: no arguments are an empty list, and not none.
func listed(args []any) []any {
	if args == nil {
		return []any{}
	}
	return args
}

// Call uses a capability this component requires: appd.Call[int]("catalog", "copies", "north", "42").
func Call[T any](capability, method string, args ...any) (T, error) {
	return To[T](ask{"op": "call", "capability": capability, "method": method, "args": listed(args)})
}

// Own asks another entrypoint of this component: itself and nobody else, in the version that is running. For one that
// puts much together: what an entrypoint answers is remembered by itself, so where one part has changed, only
// that part is made again. What is read as json.RawMessage is not looked at here: hand it on where this component wrote
// it itself, or where whoever gets it looks at all of it, as the shell does with what is on a panel.
func Own[T any](entrypoint, method string, args ...any) (T, error) {
	return To[T](ask{"op": "own", "entrypoint": entrypoint, "method": method, "args": listed(args)})
}

// Entity operates on a durable entity of a kind this component implements.
func Entity[T any](kind, id, method string, args ...any) (T, error) {
	return To[T](ask{"op": "entity", "kind": kind, "id": id, "method": method, "args": listed(args)})
}

// Entry is something another component registered with a capability.
type Entry struct {
	// What the host knows it by.
	Ref string `json:"ref"`
	// The component that registered it.
	Owner string `json:"owner"`
	// The operation it was registered with, and the id it was given.
	Operation string `json:"operation"`
	ID        string `json:"id"`
	// What was said with it: see Read.
	Data json.RawMessage `json:"data"`
	// Whether it named a handler that can be asked, with Invoke.
	Callable bool `json:"callable"`
	// The release of that component which registered it: the name it is published under, which need
	// not be the one it is installed as, and its version. Where two run side by side, the one that
	// whoever asks is given.
	Release struct {
		Name    string `json:"name"`
		Version string `json:"version"`
	} `json:"release"`
}

// Read reads what was registered into something.
func (e Entry) Read(into any) error { return json.Unmarshal(e.Data, into) }

// Entries is what has been registered with a capability this component provides or requires.
func Entries(capability, operation string) ([]Entry, error) {
	return To[[]Entry](ask{"op": "entries", "capability": capability, "operation": operation})
}

// EntriesWhere is as Entries, but only those where one property of what was said with them is this:
// `appd.EntriesWhere("desk.ui", "panel", "screen", "book")`. Where many are registered and few are
// needed, the others are not even sent.
func EntriesWhere(capability, operation, property string, is any) ([]Entry, error) {
	found, err := To[[]Entry](ask{"op": "entries", "capability": capability, "operation": operation, "where": property, "is": is})
	if err != nil {
		return nil, err
	}
	// (An app on somebody's device may be older than this question, and sends them all.)
	asked, err := plain(is)
	return slices.DeleteFunc(found, func(entry Entry) bool {
		var data map[string]any
		return entry.Read(&data) != nil || !reflect.DeepEqual(data[property], asked)
	}), err
}

// plain is something as it is read again from JSON.
func plain(value any) (read any, err error) {
	bytes, err := written(value)
	if err == nil {
		err = json.Unmarshal(bytes, &read)
	}
	return read, err
}

// Invoke calls the component behind an entry made with a capability this component provides.
func Invoke[T any](capability string, entry Entry, method string, args ...any) (T, error) {
	return To[T](ask{"op": "invokeEntry", "capability": capability, "ref": entry.Ref, "method": method, "args": listed(args)})
}

// HandOn hands on what this component was asked, all of it, to the one behind an entry, as its
// `method`. What that one says is the answer: return this as it is. Neither is read here, which is for
// a component that only decides who answers.
func HandOn(r *Request, capability string, entry Entry, method string) (any, error) {
	return To[json.RawMessage](ask{"op": "invokeEntry", "capability": capability, "ref": entry.Ref, "method": method, "args": r.Args})
}

// Register performs, during activation, one of a provider's operations. appd records the entry as
// this component's and removes it when this component leaves. `handler` is the entrypoint that is
// asked about it; empty for none.
func Register(capability, operation, id string, data any, handler string) error {
	return tell(ask{"op": "register", "capability": capability, "operation": operation, "id": id, "data": data, "handler": orNull(handler)})
}

func orNull(said string) any {
	if said == "" {
		return nil
	}
	return said
}

// Install installs, during activation, another component as a child of this one. Its configuration may name a secret, or a system
// outside, only as this component's own does: which there are for a component, the composition says.
func Install(name, artifact string, config any) error {
	return tell(ask{"op": "install", "name": name, "artifact": artifact, "config": config})
}

// Hold records an obligation: while any is held, a component that is being removed keeps serving.
func Hold(id string) error { return tell(ask{"op": "hold", "id": id}) }

// Release says that what Hold recorded is done with.
func Release(id string) error { return tell(ask{"op": "release", "id": id}) }

// Info is who this component is.
type Info struct {
	// The application, the scope, and the name it is installed under there.
	App   string `json:"app"`
	Scope string `json:"scope"`
	Name  string `json:"name"`
	// The three as one.
	Entry string `json:"entry"`
	// What is installed: "loans@1.0.0".
	Artifact string `json:"artifact"`
	// Its configuration: see Config.
	Config json.RawMessage `json:"config"`
}

var me *Info

// Me is asked of the host once: an instance only ever runs for one component, installed once.
func Me() Info {
	if me == nil {
		said, err := To[Info](ask{"op": "info"})
		if err != nil {
			return Info{}
		}
		me = &said
	}
	return *me
}

// Config is this component's configuration, as a T.
func Config[T any]() (config T) {
	_ = json.Unmarshal(Me().Config, &config)
	return
}

// Scope is the scope this component is installed in.
func Scope() string { return Me().Scope }

// InstalledAs is the name this component is installed under in its scope: what "$name" in its
// manifest stands for.
func InstalledAs() string {
	name := Me().Name
	name = name[strings.LastIndex(name, ">")+1:]
	own, _, _ := strings.Cut(name, "~")
	return own
}

// Subject is who the request being handled is from, as the scope's identity component said where
// the request entered; empty when nobody is identified. A caller cannot set it, so it is what a
// component checks before it shows or changes something that belongs to someone.
func Subject() string {
	who, _ := To[string](ask{"op": "subject"})
	return who
}

// Presented is someone who is there, and whose own device showed who they are for the request
// being handled.
type Presented struct {
	// What they agreed to has this id, and is good for one request.
	ID string `json:"id"`
	// Their id, and the scope they signed in to.
	Subject string `json:"subject"`
	KnownIn string `json:"scope"`
	// The one request they agreed to.
	For struct {
		Scope  string          `json:"scope"`
		Method string          `json:"method"`
		Path   string          `json:"path"`
		Body   json.RawMessage `json:"body"`
	} `json:"for"`
	// The names of the records their device showed ("{app}/{scope}/{kind}/{id}").
	Records []string `json:"records"`
}

// WhoPresented is who showed who they are for this request; nil when nobody did. The host has
// checked it. What they may have done to what is whose is for the component to check.
func WhoPresented() *Presented {
	who, _ := To[*Presented](ask{"op": "presented"})
	return who
}

// Now is when the request is handled, in milliseconds since 1970: the same if it is run again.
func Now() int64 {
	at, _ := To[int64](ask{"op": "now"})
	return at
}

// Minute is the same, at the start of its minute. Ask for this where a minute is near enough: what only looks
// and asks for the exact time has to run for everybody who looks, and with this at most once a
// minute for each thing it is asked.
func Minute() int64 {
	const minute = 60_000
	at, _ := To[int64](ask{"op": "now", "to": minute})
	return at - at%minute
}

// UUID is an id that nothing else has: the same if the request is run again.
func UUID() string {
	id, _ := To[string](ask{"op": "uuid"})
	return id
}

// Count says that something this component's manifest says it counts (`counts`) happened, `amount`
// times. It is counted once however often the request is run, and not at all if the request comes
// to nothing. Only a change is counted, and not from within an entity.
func Count(name string, amount uint32) error {
	return tell(ask{"op": "count", "name": name, "amount": amount})
}

// Event says that something happened others are to hear of: `Event("loan.returned", loan, map[string]any{"book": book})`.
// `kind` is what it was, `key` what it was about: the same for all that happens to one thing. The host
// keeps it in the same step in which the change is over: both are there or neither, and it is there
// once however often the request is run. Two events may arrive in another order than they happened:
// where that matters, let the record count its own changes, and say that number in `data`. Whoever
// hears of it is told what is in `data`, and nothing else of this component's. Only in a change, and
// not from within an entity. This does not wait for the host: what cannot be told so (no key, or more
// than 64 KB) ends the component later.
func Event(kind, key string, data any) error {
	return tell(ask{"op": "event", "kind": kind, "key": key, "data": data})
}

// Again has what is run after a record was changed (`after` of a kind, in the manifest) run once more, so many seconds after
// it is over, or sooner if the record is changed before that. Only such a run can ask for it.
func Again(seconds uint32) error {
	return tell(ask{"op": "again", "seconds": seconds})
}

// Sequence is the next number of a sequence this component's manifest names (`sequences`). No
// number is handed out twice.
func Sequence(name string) (uint64, error) {
	return To[uint64](ask{"op": "sequence", "name": name})
}

// Address is an address with names in it, for the path of a button or of a system outside:
// Address("/authors/:author/books", map[string]string{"author": "Ada/Bea"}) is "/authors/Ada%2FBea/books",
// and the route "/authors/:author/books" is told "Ada/Bea". What Sprintf makes of the same is the address of
// something else.
//
// After a "?" as well: "/books?by=:author". What is only known at the screen is left open: "{id}". There is
// no address for something called "", "." or "..": that is refused (422), and so is a name that is not given.
func Address(path string, names map[string]string) (string, error) {
	var whole strings.Builder
	asks := false
	for rest := path; rest != ""; {
		part, end := rest, ""
		if at := strings.IndexAny(rest, "/?=&"); at >= 0 {
			part, end = rest[:at], rest[at:at+1]
		}
		rest = rest[len(part)+len(end):]
		if name, open := strings.CutPrefix(part, ":"); open {
			said, given := names[name]
			if !given {
				return "", Refuse(422, "\"%s\" needs \"%s\"", path, name)
			}
			if !asks && (said == "" || said == "." || said == "..") {
				return "", Refuse(422, "there is no address for something called \"%s\"", said)
			}
			for _, b := range []byte(said) {
				if b >= 'a' && b <= 'z' || b >= 'A' && b <= 'Z' || b >= '0' && b <= '9' || strings.IndexByte("-._~{}", b) >= 0 {
					whole.WriteByte(b)
				} else {
					fmt.Fprintf(&whole, "%%%02X", b)
				}
			}
		} else {
			whole.WriteString(part)
		}
		whole.WriteString(end)
		asks = asks || end == "?"
	}
	return whole.String(), nil
}

// Reply is what a system outside answered.
type Reply struct {
	// Its HTTP status, and what came with it.
	Status int             `json:"status"`
	Body   json.RawMessage `json:"body"`
}

// Read reads what it answered into something.
func (r Reply) Read(into any) error { return json.Unmarshal(r.Body, into) }

// Outside asks a system this application does not run: charge a card, book a parcel. `system` is a
// name; where it is, and the key it is asked with, the composition says. If whatever runs this
// dies, the same question is asked again under the same name, so it is done once. If the system
// does not answer, this component does not hear of it: it is run again later.
//
// The code is the same wherever this component runs. Where the origin cannot be reached, or cannot reach the
// system itself, a server in a building or a device asks, if it may. Then two errors say what became of it.
// Offline: it was certainly not asked. MaybeDone: it was, and may have done it, so tell the person, and do not
// ask again by yourself.
func Outside(system, path string, body any) (Reply, error) {
	return To[Reply](ask{"op": "outside", "system": system, "path": path, "body": body})
}

// OutsideLook is Outside for a question that changes nothing there. If nobody answers, this
// component is told so (an error with status 504) and goes on with what it has. So a request that only
// looks may use it too.
func OutsideLook(system, path string, body any) (Reply, error) {
	return To[Reply](ask{"op": "outside", "system": system, "path": path, "body": body, "looks": true})
}

// OutsideHTTP is Outside for a system that goes by the method (GET, POST, PUT or DELETE) and by the
// status it answers with: OutsideHTTP("PUT", "registry", "/config/orders", body).
//
// Take Outside where something is to happen once and a refusal is an error, OutsideLook where a POST
// only asks, and this one for everything that speaks of things by their address, as most systems do.
//
// The answer is whatever the system said, a 404 or a 409 too. GET changes nothing, has no body, and
// may be used by a request that only looks: if nobody answers it, this component is told so (504).
// With the others it is as with Outside: the same question is asked again under the same name
// until it is answered, which 408, 425, 429 and 5xx are not. So the second DELETE may hear a 404,
// because the first one worked: both mean that it is gone.
//
// What stands in the path is encoded: "/books/" + url.PathEscape(title).
func OutsideHTTP(method, system, path string, body any) (Reply, error) {
	return To[Reply](ask{"op": "outside", "method": method, "system": system, "path": path, "body": body})
}

// OutsideHTTPLook is OutsideHTTP for a POST or a PUT that changes nothing there, because the system
// wants a body for a question: OutsideHTTPLook("POST", "registry", "/compatibility/orders", schema).
//
// It is as with GET: a request that only looks may use it, it is asked twice at most, and if nobody
// answers, this component is told so (504). appd cannot know whether something changes there, and
// believes this component. If something does, it happens as often as somebody looks.
func OutsideHTTPLook(method, system, path string, body any) (Reply, error) {
	return To[Reply](ask{"op": "outside", "method": method, "system": system, "path": path, "body": body, "looks": true})
}

// Line is a connection to a system outside that does not speak HTTP: a database, a broker. It is there
// for as long as this component handles its request.
type Line struct {
	line int64
	// Where it goes to.
	At string
	// Whom to sign in as there, if the composition says so, and in which way if it says that too: see
	// Prove. Empty where it does not.
	User      string
	Mechanism string
}

// Connect connects this component to a system outside that speaks a protocol of its own. Where it is, the
// composition says ("outside": { "<system>": { "tcp": "log-1.example:9092", "tls": true } }). `at` is empty, or
// another address that the system named, as the members of a cluster do of each other: the composition says
// which are allowed ("hosts": ["*.example:9092"]). It also says who signs in there, where somebody has to
// ("user", "password"): this component is told the name, and not the password.
//
// What is said there is known to this component only. So a request that only looks may connect too, and is
// not to change anything; and what a change says there is said again if the change has to be run again,
// unless this component makes sure that it is not. Nobody can connect where the application is cut off: that
// is an error (Offline), as when nobody answers.
func Connect(system, at string) (*Line, error) {
	line, err := To[struct {
		Line                int64
		At, User, Mechanism string
	}](ask{"op": "connect", "system": system, "at": at})
	if err != nil {
		return nil, err
	}
	return &Line{line: line.Line, At: line.At, User: line.User, Mechanism: line.Mechanism}, nil
}

// Send sends these bytes.
func (l *Line) Send(bytes []byte) error {
	return tell(ask{"op": "send", "line": l.line, "bytes": base64.StdEncoding.EncodeToString(bytes)})
}

// Read waits for so many bytes, no fewer and no more, for some seconds at most.
func (l *Line) Read(many int) ([]byte, error) {
	q, err := written(ask{"op": "read", "line": l.line, "many": many})
	if err != nil {
		return nil, err
	}
	// (They come as they are, after a 0, with which no JSON begins.)
	answer := exchange(q)
	if len(answer) > 0 && answer[0] == 0 {
		return answer[1:], nil
	}
	if _, err = heard[json.RawMessage](answer); err == nil {
		err = &Error{Message: "the host sent no bytes"}
	}
	return nil, err
}

// Prove signs in with a system that has both sides prove that they know the password: `by` SCRAM-SHA-256 or
// SCRAM-SHA-512. `hands` gives it what is said to it, as it wants to have that, and answers with what it says
// to it. The host works out the proof, and this component sees that.
func (l *Line) Prove(by string, hands func(said string) (string, error)) error {
	type proof struct{ Say, Expects string }
	proves := func(said string) (proof, error) {
		return To[proof](ask{"op": "proof", "line": l.line, "by": by, "said": said})
	}
	it, err := proves("")
	if err != nil {
		return err
	}
	said, err := hands(it.Say)
	if err != nil {
		return err
	}
	if it, err = proves(said); err != nil {
		return err
	}
	if said, err = hands(it.Say); err != nil {
		return err
	}
	if said != it.Expects {
		return Refuse(502, "%s does not know the password itself: it is not who it should be", l.At)
	}
	return nil
}

// Password has the host tell the system the password itself, where it wants to be told that (PLAIN), over an
// encrypted connection only. All that the system hears until then is in the composition ("says", beside "user"
// and "password"): each call sends the next message of it, and the answer to that is this component's to read. It
// is told no message, and has no say in any.
//
// Do it before anything else: once this component has sent something on a connection itself, no password is told
// there any more, and until the last of these messages is sent it can send nothing.
func (l *Line) Password() error { return tell(ask{"op": "password", "line": l.line}) }

// Undo says what to do should the request being handled come to nothing after all: the host calls
// this component's `entrypoint`, the last thing promised first, until it is done. Say in `args` what was
// done by the name the other side gave it: the ids made here are the same when the request is tried anew.
func Undo(entrypoint, method string, args ...any) error {
	return tell(ask{"op": "undo", "entrypoint": entrypoint, "method": method, "args": listed(args)})
}

// Assistant is one that somebody let in (ADR 62 and 109).
type Assistant struct {
	// For CutOff.
	ID string `json:"id"`
	// What it calls itself. Anybody can call themselves so: who it is, is its address.
	Name    string `json:"name"`
	Address string `json:"address"`
	// The shell whose tools it uses ("desk").
	Shell string `json:"shell"`
	// It may change something with them, and not only look.
	Acts bool `json:"acts"`
	// When it was let in, when it came last (to about ten minutes), and when it has to ask again,
	// however much it is used: in milliseconds since 1970.
	Since uint64 `json:"since"`
	Used  uint64 `json:"used"`
	Ends  uint64 `json:"ends"`
}

// Assistants is which of them whoever this request is for let in, for them to see and to decide
// about. Only for a component whose composition hands it that ("assistants": true in its
// configuration). The origin alone knows: at a device that is cut off this is an error with status 503.
func Assistants() ([]Assistant, error) { return To[[]Assistant](ask{"op": "assistants"}) }

// CutOff lets one of them in no more, from this moment on. False: it was not let in.
func CutOff(id string) (bool, error) { return To[bool](ask{"op": "cutOff", "id": id}) }

// Tool is one of a shell's, as its team registered it.
type Tool struct {
	// What it is called, for UseTool.
	Name string `json:"-"`
	// What it does and when to use it, said to a model.
	Description string `json:"description"`
	// The JSON schema of what it takes.
	Input json.RawMessage `json:"input"`
	// It changes something: the person presses it themselves.
	Acts bool `json:"acts"`
	// Whose it is.
	Team string `json:"team"`
}

// Tools is what a shell ("desk.ui") offers whoever this request is for, by name.
func Tools(shell string) ([]Tool, error) {
	entries, err := Entries(shell, "tool")
	all := make([]Tool, 0, len(entries))
	for _, e := range entries {
		tool := Tool{Name: e.ID}
		_ = e.Read(&tool)
		at := len(all)
		for at > 0 && all[at-1].Name > tool.Name {
			at--
		}
		all = append(all[:at], append([]Tool{tool}, all[at:]...)...)
	}
	return all, err
}

// UseTool uses a tool that looks, as the person: what its route answered. A refusal is an error
// with its status.
func UseTool[T any](shell, name string, input any) (value T, err error) {
	said, err := To[Reply](ask{"op": "tool", "shell": shell, "name": name, "input": input})
	if err != nil {
		return value, err
	}
	if said.Status >= 400 {
		var why struct{ Error Error }
		_ = said.Read(&why)
		if why.Error.Message == "" {
			why.Error.Message = fmt.Sprintf("%s was refused (%d)", name, said.Status)
		}
		why.Error.Status = said.Status
		return value, &why.Error
	}
	return value, said.Read(&value)
}

// Sleep waits, as a slow outside system would make this component wait.
func Sleep(ms uint64) { _ = tell(ask{"op": "sleep", "ms": ms}) }

// Log writes a line to the component's log. What is printed goes there too.
func Log(format string, with ...any) {
	_ = tell(ask{"op": "log", "message": fmt.Sprintf(format, with...)})
}

// ---- an entity's own durable state: only while an "entity" request is handled
//
// What anything else of a component wants kept, it gives to an entity (Entity). There is no error to look out
// for: what cannot be stored or read ends the component there, so it never goes on as if it had been, and
// whoever called it is told why.

// Get is what the entity keeps under a key, as a T; its zero value when there is nothing.
func Get[T any](key string) (value T) {
	value, _ = To[T](ask{"op": "state.get", "key": key})
	return
}

// Has says whether the entity keeps anything under a key.
func Has(key string) bool {
	kept, err := To[json.RawMessage](ask{"op": "state.get", "key": key})
	return err == nil && len(kept) > 0 && string(kept) != "null"
}

// Put keeps a value under a key, in place of what was there.
func Put(key string, value any) { _ = tell(ask{"op": "state.put", "key": key, "value": value}) }

// Delete keeps nothing under a key any more.
func Delete(key string) { _ = tell(ask{"op": "state.delete", "key": key}) }

// Kept is one thing an entity keeps.
type Kept struct {
	// Under what it is kept, and what it is, as JSON.
	Key   string          `json:"key"`
	Value json.RawMessage `json:"value"`
}

// List is what the entity keeps under every key that begins with `prefix`, in the keys' order.
func List(prefix string) []Kept {
	all, _ := To[[]Kept](ask{"op": "state.list", "prefix": prefix})
	return all
}
