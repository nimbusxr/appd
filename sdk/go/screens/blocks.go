package screens

import (
	"encoding/json"
	"fmt"
	"maps"
	"slices"

	appd "github.com/nimbusxr/appd/sdk/go"
	"github.com/nimbusxr/appd/sdk/go/blocks"
)

// Block is a building block: a row, a text, a picture, a shape. The SDK of each platform draws it by itself, with the words
// of CSS for how it looks, so a component can show what no app was built for:
//
//	Row(
//		Text("Middlemarch").Press(To("book", map[string]string{"id": "middlemarch"})).Style(blocks.Style{FontSize: new(17.0), Flex: new(1.0)}),
//		Button("Borrow", Post("/loans", map[string]any{"book": "middlemarch"}).Done("It is yours for three weeks")),
//	)
//
// The types in appd/blocks are generated from sdk/schemas/blocks.schema.json, which says what each of them means. What is
// written by hand here is how they are put together.
//
// It is what will be sent, so what another component gave stays as that component said it, also with words that this SDK does not
// know yet: Given(card).Key("emma").
type Block map[string]any

// Given is a block that another component gave.
func Given(block map[string]any) Block { return block }

// said is what one of the types says, as JSON and without what it leaves open.
func said(says any) map[string]any {
	bytes, err := json.Marshal(says)
	var to map[string]any
	if err == nil {
		err = json.Unmarshal(bytes, &to)
	}
	if err != nil {
		panic(err)
	}
	maps.DeleteFunc(to, func(_ string, value any) bool { return value == nil })
	return to
}

// with is the block with one more word beside it. The one it is made from stays as it was.
func (b Block) with(word string, says any) Block {
	b = maps.Clone(b)
	b[word] = says
	return b
}

// inside is with, for a word inside what the block is.
func (b Block) inside(kind, word string, says any) Block {
	if it, is := b[kind].(map[string]any); is {
		it = maps.Clone(it)
		it[word] = says
		return b.with(kind, it)
	}
	return b
}

func of(kind string, children []Block) Block {
	if children == nil {
		children = []Block{}
	}
	return Block{kind: map[string]any{"children": children}}
}

// Row is one beside the other.
func Row(children ...Block) Block { return of("row", children) }

// Column is one below the other.
func Column(children ...Block) Block { return of("column", children) }

// Layers is one on top of the other.
func Layers(children ...Block) Block { return of("layers", children) }

// Over is what lies over the screen and all that is on it: a sheet, a question, a menu. Where in it a child stands say its AlignSelf and
// JustifySelf, or Left, Top, Right and Bottom. It is there while its Show holds, and has the keys and the reader to itself. See Close.
func Over(children ...Block) Block { return of("over", children) }

// Grid is in so many columns.
func Grid(columns int, children ...Block) Block {
	return of("grid", children).inside("grid", "columns", columns)
}

// GridOf is in as many columns as fit, each at least so wide. See Fewest.
func GridOf(minColumn float64, children ...Block) Block {
	return of("grid", children).inside("grid", "minColumn", minColumn)
}

// Scroll is for what may be larger than its place.
func Scroll(direction blocks.Direction, children ...Block) Block {
	return of("scroll", children).inside("scroll", "direction", direction)
}

// Table has columns that line up. Each of the rows is a Row, and what is in it stands in the columns.
func Table(columns []blocks.TableColumn, rows ...Block) Block {
	return Block{"table": map[string]any{"columns": columns, "rows": rows}}
}

// Text is a line of text.
func Text(value string) Block { return TextOf(blocks.Text{Value: &value}) }

// TextOf is a text that says more, or is not known here: TextOf(blocks.Text{Chosen: new("stars")}) is what somebody chose.
func TextOf(text blocks.Text) Block { return Block{"text": said(text)} }

// Number is a number as the person's language writes it.
func Number(number float64) Block { return TextOf(blocks.Text{Number: &number}) }

// Money is an amount as the person's language writes it: Money(18.75, "EUR").
func Money(amount float64, currency string) Block {
	return TextOf(blocks.Text{Number: &amount, Currency: &currency})
}

// Time is a time (milliseconds since 1970), in the language and the time zone of the person.
func Time(at int64, format blocks.Format) Block {
	return TextOf(blocks.Text{Time: &at, Format: &format})
}

// Day is a day, "2027-01-07", in the language of the person. It is that day wherever they are: what is due on a day is no Time.
// With its year, or by Format only where that is not this year.
func Day(date string) Block { return TextOf(blocks.Text{Date: &date}) }

// Refusal is why the last press was refused, for the field of this name. While there is nothing to say, it is not there.
func Refusal(field string) Block { return TextOf(blocks.Text{Refusal: &field}) }

// Agreed is the sentence somebody said yes to on their own device, on the screen of what they came for: Agreed(who.ID), of appd.WhoPresented. The device that
// read it draws it, and no component is told it.
func Agreed(id string) Block { return TextOf(blocks.Text{Agreed: &id}) }

// Slip is this device's signed word on what it did for somebody who had agreed to it, for a piece that hands it to theirs:
// Piece("code", Object{"text": Slip(who.ID)}). The piece is told nothing for it until that is done.
func Slip(id string) Object { return Object{"$slip": id} }

// Line is one line in parts, each a text with a style of its own: Line(Text("Due back on "), Time(due, blocks.Date)).
func Line(parts ...Block) Block {
	spans := []map[string]any{}
	for _, part := range parts {
		if text, is := part["text"].(map[string]any); is {
			if style, has := part["style"]; has {
				text = maps.Clone(text)
				text["style"] = style
			}
			spans = append(spans, text)
		}
	}
	return Block{"text": map[string]any{"spans": spans}}
}

// Image is a picture: `source` is its key in the media store, or an address. Say what it shows with Label.
func Image(source string) Block { return Block{"image": said(blocks.Image{Source: source})} }

// Path is a shape, as SVG writes it, in a box of x, y, width and height. Its colours are style: Fill, Stroke.
func Path(d string, viewBox [4]float64) Block { return PathOf(blocks.Path{D: d, ViewBox: viewBox[:]}) }

// PathOf is a shape that says more: From and To, from 0 to 1, for a part of its line.
func PathOf(path blocks.Path) Block { return Block{"path": said(path)} }

// Input is something the person types, and only that. What is in it is asked for with Chosen, by this name, and Refusal says why it
// was refused.
func Input(input blocks.Input) Block { return Block{"input": said(input)} }

// Switch is on or off. What it is, is asked for with Chosen, by this name.
func Switch(name string, on bool) Block {
	return Block{"switch": said(blocks.Switch{Name: name, Value: &on})}
}

// Slider is a number between two others: Slider("pages", 300, 100, 900).Step(50).
func Slider(name string, value, min, max float64) Block {
	return Block{"slider": said(blocks.Slider{Name: name, Value: &value, Min: &min, Max: &max})}
}

// Choice is one of several, each with what it is and how it is called: Choice("size", "s", blocks.Option{Value: "s", Label: "Small"}, …).
func Choice(name, value string, options ...blocks.Option) Block {
	return Block{"choice": said(blocks.Choice{Name: name, Value: &value, Options: options})}
}

// Piece is a piece of the app's own, by the name the app gave it. Say what an app without it draws, with Fallback.
func Piece(name string, says any) Block {
	return Block{"piece": map[string]any{"name": name, "says": says}}
}

// Style is how it looks. Said twice, what the later one says counts, and what it leaves open stays.
func (b Block) Style(style blocks.Style) Block {
	both := map[string]any{}
	if had, is := b["style"].(map[string]any); is {
		maps.Copy(both, had)
	}
	maps.Copy(both, said(style))
	return b.with("style", both)
}

// When is how it looks while something is so: Is a state, Equals or AtLeast a value, MinWidth or MaxWidth. The later one counts.
func (b Block) When(so blocks.Condition, style blocks.Style) Block {
	state := compares(so)
	state["style"] = said(style)
	states, _ := b["states"].([]any)
	return b.with("states", append(slices.Clip(states), any(state)))
}

// Show: it is there only while this is so.
func (b Block) Show(so blocks.Condition) Block { return b.with("show", compares(so)) }

// Press: pressing it does this. It Posts, goes To a screen, or Puts a value on this one. An Action does as well.
func (b Block) Press(press Pressing) Block { return b.with("press", press.pressing()) }

// Hold is Press, for one that is held.
func (b Block) Hold(press Pressing) Block { return b.with("hold", press.pressing()) }

// On is what is done when a Piece says that something happened, by its own word for it: On("found", Post(…)).
func (b Block) On(what string, press Pressing) Block {
	on, _ := b["on"].(map[string]any)
	on = maps.Clone(on)
	if on == nil {
		on = map[string]any{}
	}
	on[what] = press.pressing()
	return b.with("on", on)
}

// Drag: somebody can drag it, across (X), or up and down (Y). How far is a number under its Name, and let go, it rests at the nearest of its
// Stops. Nobody is asked while the finger is down: what goes along says so beforehand, with Follow.
//
//	row.Drag(blocks.Drag{X: &blocks.Dragged{Name: "emma", OfSize: new(true), Stops: &[]blocks.Stop{{At: 0, Label: new("Keep Emma")}, {At: -1, Label: new("Remove Emma")}}}}).
//		Follow(blocks.Follow{TranslateX: &blocks.Followed{Chosen: "emma", OfSize: new(true)}})
func (b Block) Drag(drag blocks.Drag) Block { return b.with("drag", said(drag)) }

// Follow is what of it goes along with a number on the screen, on every frame: how far something was dragged or scrolled, or what a slider is
// at. How far the screen itself was scrolled is "screen/top". How much of the block itself is in sight of the Scroll that it is in is
// "block/sight": 0 while all of it is, up to 1 as it comes in from the right or from below, down to -1 as it goes on the other side.
func (b Block) Follow(follow blocks.Follow) Block { return b.with("follow", said(follow)) }

// Scrolled: how far a Scroll was scrolled is a number under this name, in points. Others Follow it, and a Put scrolls there.
func (b Block) Scrolled(name string) Block { return b.inside("scroll", "name", name) }

// Pages is Scrolled, counted in pages: 1 is as far as the Scroll is wide, or high.
func (b Block) Pages(name string) Block { return b.Scrolled(name).inside("scroll", "ofSize", true) }

// Progress is Scrolled, of all there is to scroll: 0 at the beginning, 1 at the end. Where all of it fits there is no such number, and
// AtLeast(name, 0) does not hold.
func (b Block) Progress(name string) Block { return b.Scrolled(name).inside("scroll", "ofAll", true) }

// Snap: a Scroll that stops at each of its children.
func (b Block) Snap() Block { return b.inside("scroll", "snap", true) }

// Fewest: a GridOf has no fewer columns than so many, narrower ones where there is little room. GridOf(260, cards...).Fewest(2) is two on a
// phone, and four on a wide page.
func (b Block) Fewest(columns int) Block { return b.inside("grid", "columns", columns) }

// Close is what is done when somebody wants to get out of what lies Over the screen: by Escape, by the device's way back, or by a press beside
// it. Without it there is no such way, and what is asked has to be answered.
func (b Block) Close(press Pressing) Block { return b.inside("over", "close", press.pressing()) }

// Sticky: it is scrolled with the others until it is at the upper edge, or Top away from it, and stays there.
func (b Block) Sticky() Block { return b.with("sticky", true) }

// More is for a Scroll that has more than these: when somebody comes near its end, the panel is asked for again with these values,
// which it finds in Asked.More, and answers with ShowMore.
func (b Block) More(with map[string]any) Block { return b.inside("scroll", "more", with) }

// Header: a Table whose first row stays in sight while the others are scrolled.
func (b Block) Header() Block { return b.inside("table", "header", true) }

// Step is how far one step of a Slider is. Where nothing is said it is a hundredth of the way from the least to the most.
func (b Block) Step(step float64) Block { return b.inside("slider", "step", step) }

// Format is how a Day is written: Day(due).Format(blocks.Day) has its year only where that is not this year.
func (b Block) Format(format blocks.Format) Block { return b.inside("text", "format", format) }

// Fit is how a Path or an Image fills its place.
func (b Block) Fit(fit blocks.Fit) Block {
	return b.inside("path", "fit", fit).inside("image", "fit", fit)
}

// Value is what a name on the screen has until somebody changes it.
func (b Block) Value(name string, value any) Block {
	values := map[string]any{}
	if had, is := b["values"].(map[string]any); is {
		maps.Copy(values, had)
	}
	values[name] = value
	return b.with("values", values)
}

// Transition: in so many milliseconds a change of it is seen to happen.
func (b Block) Transition(milliseconds float64) Block { return b.with("transition", milliseconds) }

// Key is which one it is among the others beside it. Where more rows come at the top of a list, an app keeps in place what somebody reads there, if the rows have one.
func (b Block) Key(key string) Block { return b.with("key", key) }

// Role is what it is for somebody who hears the screen.
func (b Block) Role(role blocks.Role) Block { return b.with("role", role) }

// Label is what it is called for somebody who hears the screen.
func (b Block) Label(label string) Block { return b.with("label", label) }

// Fallback is what is drawn instead where this cannot be: a piece that the app has not, or that finds it cannot be on this device.
func (b Block) Fallback(block Block) Block { return b.with("fallback", block) }

// DrawnBy is a block for each of these, drawn by another component: capability answers method(things) with as many blocks, in the same
// order (see DrawEach). It is asked once for all of them. Where it breaks down, or gives none for one of them, that one is plain, so
// nobody's screen is empty because of the looks.
func DrawnBy[T any](capability, method string, things []T, plain func(T) Block) []Block {
	var given []Block
	if len(things) > 0 {
		var err error
		if given, err = appd.Call[[]Block](capability, method, things); err != nil {
			appd.Log("%s of %s are drawn plainly: %s", method, capability, err)
		}
	}
	all := make([]Block, len(things))
	for i, thing := range things {
		if i < len(given) && given[i] != nil {
			all[i] = given[i]
		} else {
			all[i] = plain(thing)
		}
	}
	return all
}

// DrawEach is the other side of DrawnBy: a block for each of the things that somebody asked for, which are the nth argument. One that
// cannot be drawn is left to them, and the others are drawn. A panic ends the whole call, so answer with an error.
func DrawEach[T any](r *appd.Request, n int, draw func(T) (Block, error)) (any, error) {
	things := appd.Arg[[]T](r, n)
	all := make([]Block, len(things))
	for i, thing := range things {
		var why error
		if all[i], why = draw(thing); why != nil {
			appd.Log("not drawn: %s", why)
		}
	}
	return all, nil
}

// compares is what a condition says. One on a value says what that has to be: Equals with nil is no comparison.
func compares(so blocks.Condition) map[string]any {
	it := said(so)
	if name, on := it["$value"]; on && it["equals"] == nil && it["atLeast"] == nil && it["below"] == nil {
		panic(fmt.Sprintf(`a condition on %[1]q has nothing to compare it with: Equals (not with nil), AtLeast or Below. For "while nothing is chosen" let it begin with something, Value(%[1]q, "none"), and say Equals(%[1]q, "none")`, name))
	}
	return it
}

// Is a state, such as blocks.Pressed.
func Is(state blocks.StateName) blocks.Condition { return blocks.Condition{State: &state} }

// Equals: the value of that name is this. For "while nothing is chosen", let it begin with something and compare with that:
// Value("shelf", "none") on what is around them, and Equals("shelf", "none"). A Choice has that as an option of its own, called "Choose a
// shelf". Nothing is compared with nil.
func Equals(name string, value any) blocks.Condition {
	return blocks.Condition{Chosen: &name, Equals: value}
}

// AtLeast: the value of that name is a number, and this or more. (A text is none, "7" neither. What is typed into an input of the kind number is one.)
func AtLeast(name string, value float64) blocks.Condition {
	return blocks.Condition{Chosen: &name, AtLeast: &value}
}

// Below: the value of that name is a number, and less than this.
func Below(name string, value float64) blocks.Condition {
	return blocks.Condition{Chosen: &name, Below: &value}
}

// Points is a width in points, as all other lengths are: blocks.Style{Width: Points(64)}.
func Points(n float64) *blocks.Width { return &blocks.Width{Double: &n} }

// Percent is a width that is a share of what the block stands in, 1 to 100: blocks.Style{Width: Percent(80)}. In a row that
// scrolls it is a share of what is in sight of it.
func Percent(n int) *blocks.Width { return &blocks.Width{String: new(fmt.Sprintf("%d%%", n))} }

// MinWidth: the panel has this much room, or more.
func MinWidth(width float64) blocks.Condition { return blocks.Condition{MinWidth: &width} }

// MaxWidth: the panel has this much room, or less.
func MaxWidth(width float64) blocks.Condition { return blocks.Condition{MaxWidth: &width} }

// Pressing is what can be given to Block.Press: a Press, or what To and Action give.
type Pressing interface{ pressing() any }

// Press is what a press does.
type Press struct{ blocks.Press }

func (p Press) pressing() any { return said(p.Press) }

func (b Object) pressing() any {
	if _, is := b["screen"]; is {
		return Object{"to": b}
	}
	if action, is := b["action"]; is {
		return action
	}
	return b
}

// Post is a press that sends `body` to a route of the screen's own scope: Post("/loans", map[string]any{"to": Chosen("to")}).
func Post(path string, body any) Press { return Send("POST", path, body) }

// Send is Post with another method: Send("DELETE", "/loans/emma", nil).
func Send(method, path string, body any) Press {
	return Press{blocks.Press{Method: &method, Path: &path, Body: body}}
}

// Put changes a value on the screen, at once and without asking anybody.
func Put(name string, value any) Press { return Press{blocks.Press{Put: &map[string]any{name: value}}} }

// Done is what the screen says when it succeeds; {name} is that property of the answer.
func (p Press) Done(says string) Press { p.Press.Done = &says; return p }

// Go is the address of the screen to go to when it succeeds; {name} as in Done.
func (p Press) Go(to string) Press { p.Press.Go = &to; return p }

// Session is the property of the answer that is the person's new session; "" ends the session.
func (p Press) Session(property string) Press { p.Press.Session = &property; return p }

// Each press counts, as with a key of a calculator.
func (p Press) Each() Press { p.Press.Each = new(true); return p }

// Disabled: it cannot be pressed now.
func (p Press) Disabled(is bool) Press { p.Press.Disabled = &is; return p }

// Aside: nobody waits for it. It takes long, and nothing on the screens rests on it.
func (p Press) Aside() Press { p.Press.Aside = new(true); return p }

// Owner: the device asks for its owner first, and says what for: "To lend this book". Without their yes nothing happens. It protects
// who left their device lying open; nothing of it is sent, and it proves nothing to a component.
func (p Press) Owner(whatFor string) Press { p.Press.Owner = &whatFor; return p }

// Sign: the device signs it instead of sending it, once the person said yes to the sentence in Agrees. What was signed then stands under the name in Into, for a
// Piece that hands it to another device: Post("/returns", body).Sign(blocks.Sign{Agrees: "Hand back Emma at the main library", Into: "code"}). There it is
// done in their name, and neither side needs a connection. Where a device cannot sign, Refusal of that name says why.
func (p Press) Sign(what blocks.Sign) Press { p.Press.Sign = &what; return p }

// Visiting: somebody goes to an address outside for it, does something there that only they can do, and what they come back with is sent under
// the name came: Post("/fees", Object{"loan": "l-7", "came": Chosen("came")}).Visiting("{address}", "came"). Where to names something of
// the answer, the press is sent first, to hear where (its "at" is where they come back to, for whoever sends them back); and once more when they are back, with
// "said", what stood behind the "?". An answer without that address is the end of it. Where to is an address that is known, they leave at
// once, and {back} in it is where they come back to. Check what they came back with: they may have changed it.
func (p Press) Visiting(to, came string) Press { p.Press.Visit = &blocks.Visit{To: to, Came: came}; return p }
