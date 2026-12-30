// Package pieces is a starter package of building blocks: a button that looks like one, a sheet, a carousel. Each is a function over
// screens and blocks of the SDK and no more than that, so any app draws them as they are, and a team that wants its own look writes its own,
// or copies one of these and changes it.
//
//	import pieces "github.com/nimbusxr/appd/starters/pieces/go"
//
//	pieces.Button("Borrow", Post("/loans", Object{"book": "emma"}))
//
// The colours are words of the application's theme: ink, soft, paper, line, accent, onAccent, and danger for what was refused and what takes
// something away.
package pieces

import (
	"fmt"
	"strings"

	"github.com/nimbusxr/appd/sdk/go/blocks"
	. "github.com/nimbusxr/appd/sdk/go/screens"
)

// Words is what can be read: a string, or a text that says more, as TextOf takes it.
type Words interface{ string | blocks.Text }

// Typed is what an input is: its name, or an Input that says more, such as what kind of thing is typed.
type Typed interface{ string | blocks.Input }

func text[W Words](words W) Block {
	if it, is := any(words).(blocks.Text); is {
		return TextOf(it)
	}
	return Text(any(words).(string))
}

// Title is what is said first, in large letters.
func Title[W Words](words W) Block {
	return text(words).Role(blocks.Heading).Style(blocks.Style{TextStyle: new(blocks.Title)})
}

// Button is something to press, which looks like it: Button("Borrow", Post("/loans", Object{"book": "emma"})).
func Button[W Words](label W, press Pressing) Block {
	return text(label).
		Press(press).
		Role(blocks.Button).
		Style(blocks.Style{TextStyle: new(blocks.Headline), Color: new("onAccent"), Background: new("accent"), PaddingX: new(18.0), PaddingY: new(11.0), BorderRadius: new(12.0), AlignSelf: new(blocks.Start)}).
		When(Is(blocks.Pressed), blocks.Style{Opacity: new(0.8)}).
		When(Is(blocks.Sending), blocks.Style{Opacity: new(0.5)}).
		Transition(120)
}

// Field is something to type, what it is called above it, and below it why it was refused: Field("to", "Reader"), or
// Field(blocks.Input{Name: "mail", Kind: new(blocks.Email)}, "E-mail").
func Field[I Typed](input I, label string) Block {
	it, is := any(input).(blocks.Input)
	if !is {
		it.Name = any(input).(string)
	}
	return Column(
		Text(label).Role(blocks.RoleNone).Style(blocks.Style{TextStyle: new(blocks.Caption), Color: new("soft")}),
		Input(it).
			Label(label).
			Style(blocks.Style{Padding: new(12.0), BorderRadius: new(12.0), BorderWidth: new(1.0), BorderColor: new("line")}).
			When(Is(blocks.Focused), blocks.Style{BorderColor: new("accent")}).
			When(Is(blocks.Refused), blocks.Style{BorderColor: new("danger")}),
		Refusal(it.Name).Style(blocks.Style{TextStyle: new(blocks.Caption), Color: new("danger")}),
	).Style(blocks.Style{Gap: new(6.0)})
}

// Sheet comes up from the lower edge of the screen, over everything else, and is dragged down again. It is there while the value `name` is
// less than 1: Button("Lend it", Put("lend", 0)) opens it, and Put("lend", 1) closes it.
func Sheet(name, label string, children ...Block) Block {
	handle := Row().Style(blocks.Style{Width: Points(40), Height: new(5.0), BorderRadius: new(3.0), Background: new("line"), AlignSelf: new(blocks.Center)})
	sheet := Column(append([]Block{handle}, children...)...).
		Style(blocks.Style{Flex: new(1.0), MaxWidth: new(560.0), Padding: new(20.0), PaddingTop: new(10.0), PaddingBottom: new(32.0), Gap: new(16.0), BorderRadius: new(28.0), Background: new("paper"), BoxShadow: shadow(-6)}).
		Drag(blocks.Drag{Y: &blocks.Dragged{Name: name, OfSize: new(true), Stops: &[]blocks.Stop{stop(0, ""), stop(1, "Close")}}}).
		Follow(blocks.Follow{TranslateY: along(name)})
	return Over(
		dark().Follow(blocks.Follow{Opacity: between(name, []float64{0, 1}, []float64{0.45, 0})}),
		Row(sheet).Style(blocks.Style{AlignSelf: new(blocks.End), JustifyContent: new(blocks.Center)}),
	).Label(label).Close(Put(name, 1)).Value(name, 1).Show(Below(name, 1))
}

// Dialog is a question in the middle of the screen, over everything else. It is there while the value `name` is true:
// Button("Remove it", Put("sure", true)) opens it, and Put("sure", false) closes it.
func Dialog(name, label string, children ...Block) Block {
	dialog := Column(children...).Style(blocks.Style{AlignSelf: new(blocks.Center), JustifySelf: new(blocks.Center), MaxWidth: new(420.0), Margin: new(24.0), Padding: new(24.0), Gap: new(16.0), BorderRadius: new(24.0), Background: new("paper"), BoxShadow: shadow(6)})
	return Over(dark().Style(blocks.Style{Opacity: new(0.45)}), dialog).Label(label).Close(Put(name, false)).Show(Equals(name, true)).Transition(150)
}

func dark() Block {
	return Row().Role(blocks.RoleNone).Style(blocks.Style{Background: new("#000000")})
}
func shadow(y float64) *blocks.Shadow {
	return &blocks.Shadow{Y: &y, Blur: new(30.0), Color: "#00000033"}
}

// stop is where what is dragged comes to rest, and what it is to go there, if that is to be a button too.
func stop(at float64, label string) blocks.Stop {
	if label == "" {
		return blocks.Stop{At: at}
	}
	return blocks.Stop{At: at, Label: &label}
}

// along goes with the number of that name, counted in the block's own size.
func along(name string) *blocks.Followed { return &blocks.Followed{Chosen: name, OfSize: new(true)} }
func between(name string, from, to []float64) *blocks.Followed {
	return &blocks.Followed{Chosen: name, From: &from, To: &to}
}

// Carousel has one beside the other, each so wide: Points(264), or Percent(80) of the row. It stops at each. What is all in sight is as large
// as it is, and what is only coming in is smaller and fainter. Dots below say how far one is: the first at the beginning, the last at the end.
// Where all of them are in sight at once there are none.
func Carousel(name string, width *blocks.Width, children ...Block) Block {
	far := 1 / float64(max(len(children), 2)-1)
	// (A place around each that does not grow smaller: that is where it stops.)
	coming := func(to float64) *blocks.Followed { return between("block/sight", []float64{0, 1}, []float64{1, to}) }
	var all, dots []Block
	for n, child := range children {
		all = append(all, Column(Column(child).Follow(blocks.Follow{Scale: coming(0.92), Opacity: coming(0.6)})).Style(blocks.Style{Width: width}))
		from, to := (float64(n)-0.5)*far, (float64(n)+0.5)*far
		dots = append(dots, Row().
			Style(blocks.Style{Width: Points(8), Height: new(8.0), BorderRadius: new(4.0), Background: new("ink")}).
			Follow(blocks.Follow{Opacity: between(name, []float64{from, from, to, to}, []float64{0.25, 1, 1, 0.25})}))
	}
	return Column(
		Scroll(blocks.RowDirection, all...).Progress(name).Snap().Style(blocks.Style{Gap: new(12.0)}),
		Row(dots...).Role(blocks.RoleNone).Style(blocks.Style{Gap: new(8.0), JustifyContent: new(blocks.Center)}).Show(AtLeast(name, 0)),
	).Style(blocks.Style{Gap: new(12.0)})
}

// Swiped is a block that is swiped away to the left. What lies under it says so, `label`, and from half of the way on that letting go does it.
// Where the press is refused, the block comes back. For whoever has no finger on it a button that does the same comes into its upper corner,
// where the mouse is, or the focus of the keys.
func Swiped(name string, block Block, label string, press Press) Block {
	// (So far beside the block the button is otherwise, cut off, where a finger does not get at it.)
	const beside = 240.0
	under := Row(Text(label).Role(blocks.RoleNone).Style(blocks.Style{Color: new("paper"), FontWeight: new(600.0), Opacity: new(0.6)}).
		When(Below(name, -0.5), blocks.Style{Opacity: new(1.0), Scale: new(1.08)}).Transition(120))
	// (It is called what the stop is called, or there would be two buttons for one thing.)
	instead := Button(label, press).Style(blocks.Style{Top: new(10.0), Right: new(10.0), MaxWidth: new(beside - 20), FontSize: new(15.0), PaddingX: new(14.0), PaddingY: new(8.0), Background: new("danger"), Color: new("paper")})
	there := blocks.Style{MarginRight: new(0.0), PaddingRight: new(0.0)}
	both := Layers(block, instead).Style(blocks.Style{MarginRight: new(-beside), PaddingRight: new(beside)}).
		When(Is(blocks.Hover), there).When(Is(blocks.Focused), there).Transition(200)
	away := stop(-1, label)
	away.Press = &press.Press
	return Layers(
		under.Style(blocks.Style{JustifyContent: new(blocks.End), AlignItems: new(blocks.Center), PaddingX: new(20.0), BorderRadius: new(24.0), Background: new("danger")}).
			Follow(blocks.Follow{Opacity: between(name, []float64{-0.02, 0}, []float64{1, 0})}),
		// (What lies under it is not seen through it.)
		Column(both).Style(blocks.Style{Background: new("paper"), Overflow: new(blocks.Hidden)}).
			Drag(blocks.Drag{X: &blocks.Dragged{Name: name, OfSize: new(true), Stops: &[]blocks.Stop{stop(0, ""), away}}}).
			Follow(blocks.Follow{TranslateX: along(name)}),
	).Style(blocks.Style{Overflow: new(blocks.Hidden)})
}

// Heading is a title that stays at the upper edge while the screen is scrolled, and is smaller there. Its panel goes to the edge: Panel.Edge.
func Heading[W Words](words W) Block {
	// (It becomes smaller around its middle, and so it moves by half of what it loses.)
	title := Title(words).Style(blocks.Style{TextStyle: new(blocks.LargeTitle), Width: Points(300)})
	scrolled := []float64{0, 72}
	return Column(title.Follow(blocks.Follow{Scale: between("screen/top", scrolled, []float64{1, 0.6}), TranslateX: between("screen/top", scrolled, []float64{0, -60})})).
		Sticky().
		Style(blocks.Style{Top: new(-56.0), Height: new(112.0), JustifyContent: new(blocks.End), Padding: new(16.0), Background: new("paper")})
}

// Point is one number of a Chart, and what is said above the line while the finger is at it: Point{Says: "3 in May", N: 3}.
type Point struct {
	Says string
	N    float64
}

// Chart is a line through these numbers, from edge to edge, that one slides along: what stands above it is what the one under the finger is
// called.
func Chart(name, label string, points []Point) Block {
	last, most := float64(max(len(points), 2)-1), 1.0
	for _, point := range points {
		most = max(most, point.N)
	}
	half := func(i int, by float64) float64 { return (float64(i) + by) / last }
	var line []string
	var words []Block
	at := blocks.Dragged{Name: name, OfSize: new(true), Jump: new(true)}
	var stops []blocks.Stop
	for i, point := range points {
		line = append(line, fmt.Sprintf("%.1f %.1f", float64(i)*300/last, 96-point.N/most*88))
		here := AtLeast(name, half(i, -0.5))
		here.Below = new(half(i, 0.5))
		words = append(words, Text(point.Says).Role(blocks.RoleNone).Style(blocks.Style{JustifySelf: new(blocks.End)}).Show(here))
		stops = append(stops, stop(half(i, 0), point.Says))
	}
	if stops != nil {
		at.Stops = &stops
	}
	return Column(
		Row(Text(label).Style(blocks.Style{TextStyle: new(blocks.Headline), Flex: new(1.0)}), Layers(words...)),
		Layers(
			Path("M"+strings.Join(line, "L"), [4]float64{0, 0, 300, 100}).Fit(blocks.Fill).Style(blocks.Style{Stroke: new("accent"), StrokeWidth: new(1.5)}),
			Row(Row().Style(blocks.Style{Width: Points(2), BorderRadius: new(1.0), Background: new("ink")})).Follow(blocks.Follow{TranslateX: along(name)}),
		).
			Label(label).
			Value(name, 1).
			// (The line is in a row as wide as all of it, which stands out where that is moved. And a finger a little beside the chart is on its
			// first or last point.)
			Style(blocks.Style{Height: new(140.0), Overflow: new(blocks.Hidden), MarginX: new(-8.0), PaddingX: new(8.0)}).
			Drag(blocks.Drag{X: &at}),
	).Style(blocks.Style{Gap: new(12.0)})
}
