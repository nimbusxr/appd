// Package screens is for components that have a part of a screen.
//
// Which screens an application has, where they are and what is on them is its components' to say. A
// component describes its part as a list of pieces; it sends no markup and no script. A piece is an
// object with one key that says what it is: Of("table", …). Which pieces there are is between an
// application's components and whatever draws them: appd has no list of them. What is here is what a
// person can do with one (an Action, a way To somewhere, a value they have Chosen), and two with
// nothing to draw, Renew and Follow.
package screens

import (
	"cmp"
	"fmt"
	"strings"

	appd "github.com/nimbusxr/appd/sdk/go"
	"github.com/nimbusxr/appd/sdk/go/blocks"
)

// Object is an object as JSON has them: what somebody sends with a press, one thing a panel shows, or a part of one.
type Object map[string]any

// Of is a piece of any kind: what it is, and what it says.
func Of(kind string, says any) Object { return Object{kind: says} }

// With is the piece with one more property: item.With("note", "in blue").
func (b Object) With(key string, value any) Object {
	if value == nil {
		return b
	}
	to := b
	if len(b) == 1 {
		for _, inner := range b {
			if within, is := inner.(Object); is {
				to = within
			}
		}
	}
	to[key] = value
	return b
}

// Face is a team's face on one set of screens: which ("desk.ui"), and whose parts these are.
type Face struct{ Shell, Team string }

// Screen declares, during activation, a screen this component's manifest claims. `address` is
// where it is: "loans", "loan/:id/extend/:days". Its name is that without the parameters.
func (f Face) Screen(address, title string) error {
	return appd.Register(f.Shell, "screen", ScreenName(address), Object{"at": address, "title": title, "team": f.Team}, "")
}

// Room is how much room there is around the parts of a screen: Gap between two of them, Padding around all. (Panel.Edge is for one
// that goes to the edge all the same.)
type Room struct{ Gap, Padding uint }

// ScreenWith is Screen, and how much room there is around the parts that are on it. Whose the screen is says it for all of them: a
// panel leaves no room around itself.
func (f Face) ScreenWith(address, title string, room Room) error {
	return appd.Register(f.Shell, "screen", ScreenName(address), Object{"at": address, "title": title, "team": f.Team, "gap": room.Gap, "padding": room.Padding}, "")
}

// Panel is a part of one screen. Its Screen and its Entrypoint have to be said.
type Panel struct {
	// Screen is the name of the screen it is on, or "*" for every one.
	Screen string
	// Entrypoint is the one of this component that is asked to `render` it.
	Entrypoint string
	// Title stands over it. Left out, nothing does.
	Title string
	// Slot is where in the screen's layout it is: "announce", "strip", "hero", "main", "side", "wide"
	// or "foot". Left out, it is "main".
	Slot string
	// Order is where it is among the panels of its slot, the lowest first. Left out, it is 10.
	Order int
	// Edge: it goes to the edge of the screen, whatever Room the others have around them.
	Edge bool
	// Alike: it is the same on every screen. It is told nothing of the present one (Asked has no Screen, no
	// ID and no Params), so it cannot say anything that holds only there. In return a screen that nobody has
	// opened yet does not wait for it: appd still knows what it said on another.
	Alike bool
}

// Panel puts, during activation, a panel on a screen. `id` is its name among this component's:
//
//	Desk.Panel("held", screens.Panel{Screen: "book", Entrypoint: "Held", Title: "On hold", Slot: "side", Order: 20})
//
// One without its Screen or its Entrypoint is an error, and the component is not installed.
func (f Face) Panel(id string, panel Panel) error {
	if panel.Screen == "" || panel.Entrypoint == "" {
		return fmt.Errorf("the panel %q has to say its Screen and its Entrypoint", id)
	}
	return appd.Register(f.Shell, "panel", id, Object{"screen": panel.Screen, "slot": cmp.Or(panel.Slot, "main"), "order": cmp.Or(panel.Order, 10), "title": panel.Title, "edge": panel.Edge, "alike": panel.Alike, "team": f.Team}, panel.Entrypoint)
}

// Way is an entry of the navigation. Its Label and where it leads To have to be said.
type Way struct {
	// Label is what it is called, for people.
	Label string
	// To is the name of the screen it leads to. Where that screen's address says of what it is,
	// "branch/:branch/loans", the way leads to the one of what the present screen is of, and is left
	// out on a screen that is of no branch.
	To string
	// Icon is the name of a picture: which there are is for whatever draws the application to say.
	Icon string
	// Order is where it is among the ways in, the lowest first. Left out, it is 10.
	Order int
	// Entrypoint is the one of this component that is asked for the entry's `badge` each time. Left out,
	// nobody is asked.
	Entrypoint string
	// Alike: its badge is the same on every screen, and it is told nothing of the present one, as a Panel is
	// that says so. Where it leads still goes by the screen.
	Alike bool
}

// Nav adds, during activation, a way in to the navigation. `id` is its name among this component's:
//
//	Desk.Nav("loans", screens.Way{Label: "Loans", To: "loans", Icon: "book", Order: 20, Entrypoint: "Overdue"})
//
// One without its Label or its To is an error, and the component is not installed.
func (f Face) Nav(id string, way Way) error {
	if way.Label == "" || way.To == "" {
		return fmt.Errorf("the way in %q has to say its Label and where it leads To", id)
	}
	return appd.Register(f.Shell, "nav", id, Object{"label": way.Label, "icon": way.Icon, "to": way.To, "order": cmp.Or(way.Order, 10), "alike": way.Alike, "team": f.Team}, way.Entrypoint)
}

// Tool offers, during activation, one of this scope's routes to assistants. `input` is the JSON
// schema of what it takes. What `path` leaves open, the route leaves open too: "/loans/{id}" is
// for "/loans/:id". A tool that `acts` changes something, and the person is asked first.
func (f Face) Tool(name, description, method, path string, input any, acts bool) error {
	return appd.Register(f.Shell, "tool", name, Object{"description": description, "method": method, "path": path, "input": input, "acts": acts, "team": f.Team}, "")
}

// ScreenName is the name of the screen at an address: the address without its parameters.
func ScreenName(address string) string {
	var fixed []string
	for _, part := range strings.Split(address, "/") {
		if part != "" && part[0] != ':' {
			fixed = append(fixed, part)
		}
	}
	return strings.Join(fixed, "/")
}

// Asked is what a panel is asked to render for.
type Asked struct {
	// The screen's name.
	Screen string `json:"screen"`
	// What the screen is of: the first of its parameters. And all of them by name.
	ID     string            `json:"id"`
	Params map[string]string `json:"params"`
	// The scope the shell is installed in.
	Scope string `json:"scope"`
	// Where the person is, when their device said so.
	Place *struct{ Lat, Lng float64 } `json:"place"`
	// Somebody came near the end of a list that has more: what it said to go on with (Block.More). Else nil.
	More map[string]any `json:"more"`
}

// AskedOf reads it from the request to `render`.
func AskedOf(r *appd.Request) Asked { return appd.Arg[Asked](r, 0) }

// Show is what `render` answers: building blocks, one below the other with some room between them, or pieces of the app's own.
func Show[T Object | Block](contents ...T) (any, error) {
	return Object{"blocks": shown(contents)}, nil
}

func shown[T Object | Block](contents []T) any {
	all, are := any(contents).([]Block)
	if !are {
		return contents
	}
	if len(all) != 1 {
		all = []Block{Column(all...).Style(blocks.Style{Gap: new(12.0)})}
	}
	return []Object{{"blocks": all}}
}

// ShowTitled is Show, and the screen takes this as its title.
func ShowTitled[T Object | Block](title string, contents ...T) (any, error) {
	return Object{"blocks": shown(contents), "screenTitle": title}, nil
}

// ShowMore is what `render` answers when it was asked for more of a list (Asked.More): what comes after those that are there, and
// what to go on with, or nil where that was all.
func ShowMore(more map[string]any, contents ...Block) (any, error) {
	said := Object{"blocks": contents}
	if more != nil {
		said["more"] = more
	}
	return Object{"blocks": []Object{said}}, nil
}

// Head is what the page of a screen says of itself before any script runs: to a search engine, or to a messenger that shows
// what is behind a link somebody sent. Whoever owns the screen says it, with what one of its panels shows. It is asked for
// nobody in particular, and the same for all. All of it may be left out: a page has its screen's title at least.
type Head struct {
	// Title is what stands above the page and on a link to it. Left out, it is the screen's title and what the application is called.
	Title string `json:"title,omitempty"`
	// Description is a sentence or two.
	Description string `json:"description,omitempty"`
	// Image is a picture of it: its whole address, one within this scope ("/covers/emma.jpg"), or a name among the application's
	// pictures ("emma.jpg").
	Image string `json:"image,omitempty"`
	// Meta is anything else that others look for on a page and appd knows nothing of.
	Meta []Meta `json:"meta,omitempty"`
}

// Meta is one of those. It has a Name or a Property, as whoever looks for it wants it.
type Meta struct {
	// Name is what it is called: "robots".
	Name string `json:"name,omitempty"`
	// Property is the same for what is called a property, as Open Graph's "og:type".
	Property string `json:"property,omitempty"`
	// Content is what it says.
	Content string `json:"content"`
}

// ShowHeaded is ShowTitled, and the screen's page says this of itself.
func ShowHeaded[T Object | Block](title string, head Head, contents ...T) (any, error) {
	return Object{"blocks": shown(contents), "screenTitle": title, "head": head}, nil
}

// Hide is what `render` answers when the panel has nothing to say right now: it is left out.
func Hide() (any, error) { return nil, nil }

// Action is a button. Where a name is in its path, make that with appd.Address: a name may have a "/" in it.
// Pressing it sends `body` (nil: none) to a route of the screen's own scope, as
// the person at the screen. With With: `name`, `done` (what the screen says when it succeeds), `go`
// (the screen to go to), `style`, `session` (the property of the answer that is their new session),
// `each` (true: each press counts, as with a key of a calculator) and `aside` (true: it takes long, and
// what is pressed after it does not wait for it; only where nothing on the screens rests on it).
//
// With "GET" it only looks: more rows of a long list, or what fits a word. What `body` asks for goes into the
// address instead, the page is handed the route's answer, and nothing on the screen is asked for again. With
// "QUERY" it is the same, and `body` stays one: for what is long, or is not to be written down on its way, as an
// address is.
func Action(label, method, path string, body any) Object {
	return Of("action", Object{"label": label, "method": method, "path": path}.With("body", body))
}

// Chosen, in an Action's body, is what the person chose or typed at the screen under that name. It is null while nobody has
// touched the field, and "" once somebody emptied it again: where a field may be left out, take both for nothing. In one for a
// number, what is no number is the text as it was typed.
func Chosen(name string) Object { return Object{"$value": name} }

// Offer is a button that uses one of the shell's tools as the person at the screen.
func Offer(label, shell, tool string, input any, tell string) Object {
	return Action(label, "POST", fmt.Sprintf("/_tools/%s/%s?tell=%s", shell, tool, tell), input)
}

// To is where a link goes, or a button once it is done (With(…, "go", To(…))): a screen of the same shell by its name,
// and what it is of, by the names its owner gave its parameters. That may be called anything, also with a "/" in it; what
// is only known at the screen is left open ("{id}"). An address ("book/42") can be given wherever this can.
func To(screen string, with map[string]string) Object { return Object{"screen": screen, "with": with} }

// Renew: while the panel is shown, `path` is asked at once and then every so many seconds.
func Renew(path string, every int) Object {
	return Of("renew", Object{"method": "POST", "path": path, "every": max(every, 2)})
}

// Follow: while it is shown, the device says where it is, to `path`; `says` tells the person so.
func Follow(path, says string) Object {
	return Of("follow", Object{"method": "POST", "path": path, "says": says})
}
