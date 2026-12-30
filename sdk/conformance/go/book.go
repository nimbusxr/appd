package main

import (
	"fmt"

	appd "github.com/nimbusxr/appd/sdk/go"
	"github.com/nimbusxr/appd/sdk/go/blocks"
	. "github.com/nimbusxr/appd/sdk/go/screens"
	pieces "github.com/nimbusxr/appd/starters/pieces/go"
)

const (
	ring = "M 32 4 A 28 28 0 1 1 31.99 4"
	star = "M12 2l3.1 6.3 6.9 1-5 4.9 1.2 6.8L12 17.8 5.8 21 7 14.2 2 9.3l6.9-1z"
	hill = "M0 60 C 40 20 80 90 130 50 S 220 30 300 70 L 300 120 L 0 120 Z"
)

func cover(title, by string) Block {
	return Layers(
		Column().Style(blocks.Style{Height: new(220.0), Gradient: &blocks.Gradient{Angle: new(160.0), Colors: []string{"#1b3a4b", "#5b8a72"}}, BorderRadius: new(24.0)}),
		Path(hill, [4]float64{0, 0, 300, 120}).Fit(blocks.Fill).Style(blocks.Style{Height: new(120.0), Left: new(0.0), Right: new(0.0), Bottom: new(0.0), Fill: new("#ffffff22")}),
		Column(
			Text(title).Role(blocks.Heading).Style(blocks.Style{FontSize: new(34.0), FontWeight: new(700.0), Color: new("#ffffff"), LetterSpacing: new(-0.6)}),
			Text(by).Style(blocks.Style{FontSize: new(15.0), Color: new("#ffffffcc")}),
		).Style(blocks.Style{Left: new(22.0), Bottom: new(20.0), Gap: new(4.0)}),
	).Style(blocks.Style{Height: new(220.0), BorderRadius: new(24.0), Overflow: new(blocks.Hidden)})
}

func read(percent float64) Block {
	line := blocks.Style{Width: Points(64), Height: new(64.0), Stroke: new("line"), StrokeWidth: new(7.0)}
	box := [4]float64{0, 0, 64, 64}
	return Layers(
		Path(ring, box).Style(line),
		PathOf(blocks.Path{D: ring, ViewBox: box[:], From: new(0.0), To: new(percent / 100)}).Style(line).
			Style(blocks.Style{Stroke: new("accent"), StrokeLinecap: new(blocks.Round)}).Transition(600),
		Text(fmt.Sprintf("%.0f%%", percent)).Style(blocks.Style{FontSize: new(15.0), FontWeight: new(700.0), AlignSelf: new(blocks.Center), JustifySelf: new(blocks.Center)}),
	).Role(blocks.ImageRole).Label(fmt.Sprintf("%.0f percent read", percent)).Style(blocks.Style{Width: Points(64), Height: new(64.0)})
}

func stars() (all []Block) {
	for i, label := range []string{"One star", "Two stars", "Three stars"} {
		all = append(all, Path(star, [4]float64{0, 0, 24, 24}).Label(label).Press(Put("stars", i+1)).
			Style(blocks.Style{Width: Points(40), Height: new(40.0), Fill: new("line")}).
			When(AtLeast("stars", float64(i+1)), blocks.Style{Fill: new("#f2a900")}).Transition(150))
	}
	return all
}

// The page of sdk/schemas/book.json.
func book() Block {
	card := blocks.Style{Padding: new(16.0), BorderRadius: new(20.0), BorderWidth: new(1.0), BorderColor: new("line")}
	strong := blocks.Style{FontSize: new(17.0), FontWeight: new(600.0)}
	return Column(
		cover("Persuasion", "Jane Austen, 1817"),
		Row(
			read(62),
			Column(
				Text("Due back on Friday").Style(strong),
				Text("96 pages left, about 18 a day").Style(blocks.Style{FontSize: new(14.0), Color: new("soft")}),
			).Style(blocks.Style{Flex: new(1.0), Gap: new(2.0)}),
			Text("Keep longer").Press(Post("/loans/persuasion/longer", Object{})).
				Style(blocks.Style{PaddingX: new(16.0), PaddingY: new(10.0), BorderRadius: new(99.0), Background: new("accent"), Color: new("onAccent"), FontWeight: new(600.0), FontSize: new(15.0)}).
				When(Is(blocks.Pressed), blocks.Style{Scale: new(0.96), Opacity: new(0.85)}).Transition(120),
		).Style(card).Style(blocks.Style{Gap: new(14.0), AlignItems: new(blocks.Center)}),
		Column(
			Text("How did you like it?").Style(strong),
			Row(stars()...).Style(blocks.Style{Gap: new(8.0)}),
			Text("Send it").Show(AtLeast("stars", 1)).Press(Post("/books/persuasion/stars", Object{"stars": Chosen("stars")})).
				Style(blocks.Style{PaddingX: new(16.0), PaddingY: new(12.0), BorderRadius: new(14.0), Background: new("ink"), Color: new("paper"), FontWeight: new(600.0), TextAlign: new(blocks.Center)}).Transition(200),
		).Style(blocks.Style{Gap: new(12.0), Padding: new(16.0), BorderRadius: new(20.0), Background: new("light-dark(#f6f3ec, #23211c)")}),
		Piece("map", Object{"at": "Main library", "lat": 52.37, "lon": 4.89}).
			Fallback(Row(Text("On the shelf in the main library, second floor").Style(blocks.Style{FontSize: new(15.0), Flex: new(1.0)})).Style(card)),
	).Style(blocks.Style{Gap: new(16.0), Padding: new(16.0), MaxWidth: new(640.0)})
}

// Whatever else there is to say in blocks, once.
func allBlocks() (any, error) {
	wide := AtLeast("stars", 1)
	wide.MinWidth = new(480.0)
	return Show(
		Text("Emma").Role(blocks.Heading).Style(blocks.Style{TextStyle: new(blocks.Title)}),
		Input(blocks.Input{Name: "mail", Kind: new(blocks.Email), Placeholder: new("ada@example.org")}).Label("E-mail").When(Is(blocks.Refused), blocks.Style{BorderColor: new("danger")}),
		Refusal("mail"),
		Text("Borrow").Press(Post("/loans", Object{"book": "emma", "mail": Chosen("mail")}).Done("Yours.").Go("loan/{id}").Session("token").Each().Aside()).Role(blocks.Button),
		Line(Text("Due back on "), Time(1766440000000, blocks.Date).Style(blocks.Style{FontWeight: new(600.0)}), Money(18.75, "EUR")),
		Line(Time(1766440000000, blocks.Day), Day("2027-01-07"), Day("2027-01-07").Format(blocks.Day)),
		TextOf(blocks.Text{Chosen: new("stars")}).Value("stars", 2).Show(Equals("tab", "about")),
		Text("Wide").Key("wide").When(wide, blocks.Style{Opacity: new(1.0)}).When(MaxWidth(300), blocks.Style{Opacity: new(0.0)}),
		Table([]blocks.TableColumn{{Align: new(blocks.End), Rank: new(int64(1))}}, Row(Number(3)).Hold(To("book", map[string]string{"id": "emma"}))).Header(),
		Switch("remind", true),
		Slider("pages", 300, 100, 900).Step(50),
		Choice("branch", "main", blocks.Option{Value: "main", Label: "Main library"}, blocks.Option{Value: "east", Label: "East branch"}),
		Scroll(blocks.RowDirection, Image("emma").Fit(blocks.Contain).Label("The cover")).More(map[string]any{"after": "emma"}),
		Grid(2, Text("Remove").Press(Send("DELETE", "/loans/emma", nil).Disabled(true))),
		Text("Lend").Press(Post("/lend/emma", Object{}).Owner("To lend this book")),
		Text("Pay the fee").Press(Post("/fees", Object{"loan": "l-7", "came": Chosen("came")}).Visiting("{address}", "came")),
		Text("Hand it back").Press(Post("/returns", Object{"book": "emma"}).Sign(blocks.Sign{Agrees: "Hand back Emma", Into: "code", Holds: new("30s"), Records: &[]string{"main/card/ada"}, Came: new("answer")})),
		Agreed("a-7"),
		Piece("code", Object{"text": Slip("a-7")}),
		Piece("scanner", Object{"name": "code"}).On("found", To("book", map[string]string{"id": "emma"})).On("lost", Put("code", "")),
		Over(Text("Lend it").Drag(blocks.Drag{Y: &blocks.Dragged{Name: "lend", OfSize: new(true), Stops: &[]blocks.Stop{{At: 0}, {At: 1, Label: new("Close")}}}}).
			Follow(blocks.Follow{TranslateY: &blocks.Followed{Chosen: "lend", OfSize: new(true)}})).Close(Put("lend", 1)).Show(Below("lend", 1)),
		Text("Emma").Drag(blocks.Drag{X: &blocks.Dragged{Name: "emma", Min: new(-1.0), Max: new(0.0), Jump: new(true), Stops: &[]blocks.Stop{{At: 0, Label: new("Keep Emma")}, {At: -1, Label: new("Remove Emma"), Press: new(Send("DELETE", "/wanted/emma", nil).Press)}}}}).
			Follow(blocks.Follow{Opacity: &blocks.Followed{Chosen: "emma", From: &[]float64{-1, 0}, To: &[]float64{0, 1}}}),
		Scroll(blocks.RowDirection, Text("Emma")).Pages("new").Snap(),
		Text("All books").Sticky(),
		Column(Text("North").Press(Put("branch", "north")).Role(blocks.Radio)).Label("Which branch?"),
		// (Three quarters of a row, of what is in sight of one that scrolls, of a column, and of a sheet.)
		Row(Text("Emma").Style(blocks.Style{Width: Percent(75)})), Scroll(blocks.RowDirection, Text("Emma").Style(blocks.Style{Width: Percent(75)})), Column(Text("Emma").Style(blocks.Style{Width: Percent(75)})),
		Over(Text("Emma").Style(blocks.Style{Width: Percent(75)})).Close(Put("emma", 0)).Show(Equals("emma", 1)),
		// (How far a row was scrolled of all there is, and how much of one in it is in sight.)
		Scroll(blocks.RowDirection, Text("Emma").Follow(blocks.Follow{Scale: &blocks.Followed{Chosen: "block/sight", From: &[]float64{0, 1}, To: &[]float64{1, 0.92}}})).Progress("new").Show(AtLeast("new", 0)),
		GridOf(160, Text("As ever").Press(Action("Lend", "POST", "/loans", Object{}).With("done", "Lent."))).Fewest(2),
	)
}

// More of a list that was asked for, and where it goes on.
func moreBlocks() (any, error) { return ShowMore(map[string]any{"after": "emma"}, Text("Emma")) }

func headedBlocks() (any, error) {
	return ShowHeaded("Emma", Head{Description: "By Jane Austen"}, Text("Emma"))
}

// Cards that another component draws, or does not.
func cards() (any, error) {
	var all []Block
	for _, how := range []string{"cards", "broken"} {
		all = append(all, DrawnBy("card.ui", how, []string{"Emma", "Walden", "Villette"}, func(title string) Block { return Text(title) })...)
	}
	for i, card := range all {
		all[i] = card.Key("k")
	}
	return Show(all...)
}

// What is drawn for another component, but for what cannot be.
func drawEach(r *appd.Request) (any, error) {
	return DrawEach(r, 0, func(title string) (Block, error) {
		if title == "" {
			return nil, appd.Refuse(422, "it has a title")
		}
		return Text(title), nil
	})
}

// What the starter package has (starters/pieces), each once, and where a piece goes by how many it is given, with others too.
func starterPieces() (any, error) {
	var days []pieces.Point
	for n := range 17 {
		days = append(days, pieces.Point{Says: fmt.Sprintf("Day %d", n), N: float64(n*n%7) - 1.5})
	}
	return Show(
		pieces.Title("Emma"),
		pieces.Title(blocks.Text{Chosen: new("name")}),
		pieces.Button("Borrow", Post("/loans", Object{"book": "emma"})),
		pieces.Button("Emma", To("book", map[string]string{"id": "emma"})),
		pieces.Field("to", "Reader"),
		pieces.Field(blocks.Input{Name: "mail", Kind: new(blocks.Email), Placeholder: new("ada@example.org")}, "E-mail"),
		pieces.Sheet("lend", "Lend it", Text("For three weeks"), Text("To Ada")),
		pieces.Dialog("sure", "Stop waiting", Text("Stop waiting?")),
		pieces.Carousel("new", Points(264), Text("Emma"), Text("Walden"), Text("Villette"), Text("Persuasion")),
		pieces.Carousel("one", Percent(80), Text("Emma")),
		pieces.Carousel("none", Points(264)),
		pieces.Swiped("emma", Text("Emma"), "Give it back", Post("/loans/emma/back", Object{})),
		pieces.Heading("All books"),
		pieces.Heading(blocks.Text{Chosen: new("shelf")}),
		pieces.Chart("month", "How often it was lent", []pieces.Point{{Says: "3 in May", N: 3}, {Says: "5 in June", N: 5}}),
		pieces.Chart("days", "How often it was looked at", days),
		pieces.Chart("once", "Lent once", []pieces.Point{{N: 0.35}}),
		pieces.Chart("never", "Never lent", nil),
	)
}
