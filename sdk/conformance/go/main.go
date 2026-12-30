// Uses everything the Go SDK has, once: what ../rust/src/lib.rs does, as Go says it.
package main

import (
	"encoding/json"
	"errors"
	"strings"

	appd "github.com/nimbusxr/appd/sdk/go"
	. "github.com/nimbusxr/appd/sdk/go/screens"
)

func init() { appd.Handle(handle) }
func main() {}

type (
	list = []any
	with = map[string]any
	raw  = json.RawMessage
)

func why(err error) any {
	var status any
	if s := appd.StatusOf(err); s != 0 {
		status = s
	}
	fields, word := map[string]string{}, any(nil)
	if e, is := err.(*appd.Error); is && e.Fields != nil {
		fields = e.Fields
	}
	if e, is := err.(*appd.Error); is && e.Reason != "" {
		word = e.Reason
	}
	return with{"message": err.Error(), "status": status, "offline": appd.Offline(err), "unknown": appd.MaybeDone(err), "fields": fields, "why": word}
}
func orWhy(said raw, err error) any {
	if err != nil {
		return why(err)
	}
	return said
}

func unanswered(said appd.Reply, err error) any {
	if err != nil {
		return why(err)
	}
	return said
}

// unfound: what may have been done is not taken for something that is not there.
func unfound() any {
	_, _, err := appd.Found(appd.Outside("printer", "/slips", with{"n": 2}))
	return why(err)
}

// must: this component stops at the first thing that goes wrong, which nothing should.
func must[T any](value T, err error) T {
	if err != nil {
		panic(err)
	}
	return value
}
func done(err error) { must(0, err) }

func orNull(said string) any {
	if said == "" {
		return nil
	}
	return said
}

func found(method string, args ...any) any {
	said, there, err := appd.Found(appd.Call[raw]("stock", method, args...))
	if err != nil {
		return why(err)
	}
	if !there {
		return nil
	}
	return said
}

// What is said to a system that does not speak HTTP. (The bytes that come have no text in them.)
func lines() (any, error) {
	line, quiet := must(appd.Connect("log", "")), must(appd.Connect("quiet", "quiet-2.example:5432"))
	every := make([]byte, 256)
	for i := range every {
		every[i] = byte(i)
	}
	for _, many := range []int{0, 1, 2, 3, 256} {
		done(line.Send(every[:many]))
	}
	told := list{}
	hands := func(answer string) func(string) (string, error) {
		return func(said string) (string, error) {
			told = append(told, answer+" "+said)
			if strings.HasPrefix(said, "n,,") {
				return "r=abcd,s=c2FsdA==,i=4096", nil
			}
			return answer, nil
		}
	}
	did := func(err error) any {
		if err != nil {
			return why(err)
		}
		return "done"
	}
	read := func(line *appd.Line, many int) any {
		heard, err := line.Read(many)
		if err != nil {
			return why(err)
		}
		all := list{}
		for _, one := range heard {
			all = append(all, one)
		}
		return all
	}
	connects := func(system string) any { _, err := appd.Connect(system, ""); return did(err) }
	hungUp := func(string) (string, error) { return "", appd.Refuse(502, "it hung up") }
	return appd.OK(with{
		"lines":    list{list{line.At, orNull(line.User), orNull(line.Mechanism)}, list{quiet.At, orNull(quiet.User), orNull(quiet.Mechanism)}},
		"read":     list{read(line, 0), read(line, 5), read(line, 256), read(line, 1001), read(quiet, 5)},
		"proved":   list{did(line.Prove("SCRAM-SHA-256", hands("v=ok"))), did(line.Prove("SCRAM-SHA-512", hands("v=no"))), did(line.Prove("SCRAM-SHA-256", hungUp)), did(quiet.Prove("SCRAM-SHA-256", hands("v=ok")))},
		"password": list{did(line.Password()), did(quiet.Password())}, "told": told,
		"sent": did(quiet.Send([]byte("x"))), "away": connects("away"), "nowhere": connects("nowhere"),
	})
}

func hosts() (any, error) {
	entry := must(appd.Entries("board", "note"))[0]
	var tools list
	for _, t := range must(appd.Tools("shop.ui")) {
		tools = append(tools, list{t.Name, t.Description, t.Input, t.Acts, t.Team})
	}
	letIn := list{}
	for _, a := range must(appd.Assistants()) {
		letIn = append(letIn, list{a.ID, a.Name, a.Address, a.Shell, a.Acts, a.Since, a.Used, a.Ends})
	}
	who := appd.WhoPresented()
	done(appd.Register("board", "note", "n1", with{"says": "<b>&"}, "Note"))
	done(appd.Register("board", "note", "n2", with{}, ""))
	done(appd.Install("child", "child@1.0.0", with{"a": 1}))
	done(appd.Hold("h1"))
	done(appd.Release("h1"))
	done(appd.Count("sold", 3))
	done(appd.Event("loan.returned", "l1", with{"book": "b1"}))
	done(appd.Again(60))
	done(appd.Undo("Undo", "back", "x", 1))
	appd.Sleep(5)
	appd.Log("a %s", "line")
	return with{
		"call": must(appd.Call[raw]("stock", "level", "é", 2, nil, true, with{"a": list{1}})), "bare": must(appd.Call[raw]("stock", "all")),
		"entity": must(appd.Entity[raw]("bag", "b1", "add", "tee")),
		"entry":  list{entry.Ref, entry.Owner, entry.Operation, entry.ID, entry.Data, entry.Callable, entry.Release.Name, entry.Release.Version}, "invoked": must(appd.Invoke[raw]("board", entry, "draw", 1)),
		"some": len(must(appd.EntriesWhere("board", "note", "says", "hi"))), "none": len(must(appd.EntriesWhere("board", "note", "says", with{"a": list{1}}))),
		"config": appd.Config[raw](), "scope": appd.Scope(), "name": appd.InstalledAs(), "subject": appd.Subject(),
		"presented": list{who.ID, who.Subject, who.KnownIn, who.For.Scope, who.For.Method, who.For.Path, who.For.Body, who.Records},
		"now":       appd.Now(), "minute": appd.Minute(), "uuid": appd.UUID(), "sequence": must(appd.Sequence("orders")),
		"outside": must(appd.Outside("bank", "/charge", with{"cents": 5})), "look": must(appd.OutsideLook("bank", "/rate", nil)), "put": must(appd.OutsideHTTP("PUT", "bank", "/limits/ada", with{"cents": 7})), "get": must(appd.OutsideHTTP("GET", "bank", "/limits/ada", nil)), "check": must(appd.OutsideHTTPLook("PUT", "bank", "/limits/check", with{"cents": 7})),
		"unanswered": list{unanswered(appd.Outside("printer", "/slips", with{"n": 1})), unanswered(appd.Outside("mail", "/letters", with{"n": 1})), unanswered(appd.OutsideLook("slow", "/rate", nil)), unfound()},
		"tools":      tools,
		"used":       must(appd.UseTool[raw]("shop.ui", "find", with{"q": "tee"})), "refused": orWhy(appd.UseTool[raw]("shop.ui", "refuse", with{})), "wordless": orWhy(appd.UseTool[raw]("shop.ui", "wordless", with{})),
		"assistants": letIn, "cut": list{must(appd.CutOff("q1")), must(appd.CutOff("q9"))},
		"missing": orWhy(appd.Call[raw]("stock", "missing")), "away": orWhy(appd.Call[raw]("stock", "away")), "broken": orWhy(appd.Call[raw]("stock", "broken")),
		"found": list{found("level", 1), found("missing"), found("away"), found("hidden"), found("broken")},
	}, nil
}

func screen() (any, error) {
	face := Face{Shell: "shop.ui", Team: "Tests"}
	done(face.Screen("order/:id/return/:line", "Return"))
	done(face.ScreenWith("cover", "Cover", Room{Gap: 24, Padding: 16}))
	done(face.Panel("p", Panel{Screen: "home", Entrypoint: "Panel"}))
	done(face.Panel("q", Panel{Screen: "home", Entrypoint: "Panel", Title: "A panel", Slot: "side", Order: 20, Edge: true}))
	done(face.Nav("n", Way{Label: "Home", To: "home"}))
	done(face.Nav("m", Way{Label: "Bag", To: "bag", Icon: "bag", Order: 2, Entrypoint: "Badge"}))
	done(face.Tool("find", "Finds", "GET", "/find/{q}", with{"type": "object"}, false))
	head := Head{Title: "All there is", Description: "Two lines", Image: "/covers/all.jpg", Meta: []Meta{{Name: "robots", Content: "noindex"}, {Property: "og:type", Content: "book"}}}
	return ShowHeaded("All", head,
		Of("text", "a"), Of("card", Object{"title": "b"}).With("note", "c").With("nothing", nil), Object{"title": "d"}.With("note", "e"),
		Action("Go", "POST", "/go", with{"size": Chosen("size")}), Action("Bare", "DELETE", "/go", nil).With("done", "Gone"),
		Offer("Add", "shop", "add", with{"sku": "tee"}, "/told"),
		Of("link", Object{"to": To("product", map[string]string{"sku": "tee"})}), Renew("/fresh", 1), Follow("/here", "says so"),
	)
}

func asked(r *appd.Request) (any, error) {
	h, a, c := r.HTTP(), appd.Arg[Asked](r, 1), r.Condition()
	var place, device any
	if a.Place != nil {
		place = list{a.Place.Lat, a.Place.Lng}
	}
	if c.Device != nil {
		device = list{c.Device.Key, orNull(c.Device.Name), c.Device.Registered}
	}
	return appd.Created(with{
		"target": r.Target(), "method": r.Method, "http": list{h.Method, h.Path, h.Param("id"), h.Param("none"), h.Under, h.Query, h.Body, h.ContentType, h.Accept, h.Follows, h.WantsPage()},
		"asked":     list{a.Screen, a.ID, a.Params["sku"], a.Scope, place},
		"condition": list{c.Name, c.Scope, orNull(c.Session), orNull(c.Subject), device},
	})
}

func needs(r *appd.Request) (any, error) {
	http, texts, numbers := r.HTTP(), list{}, list{}
	for _, name := range []string{"word", "many", "half", "empty", "none", "deep", "other"} {
		if text, err := http.Text(name); err != nil {
			texts = append(texts, why(err))
		} else {
			texts = append(texts, text)
		}
		if number, err := http.Int(name); err != nil {
			numbers = append(numbers, why(err))
		} else {
			numbers = append(numbers, number)
		}
	}
	return appd.OK(list{texts, numbers})
}

func kept(r *appd.Request) (any, error) {
	before := appd.Has("n")
	appd.Put("n", with{"a": list{1, "<&>"}})
	appd.Delete("m")
	n, m, all := appd.Get[raw]("n"), appd.Get[any]("m"), list{}
	for _, one := range appd.List("n") {
		all = append(all, list{one.Key, one.Value})
	}
	return list{r.Target(), r.ID, before, n, m, all}, nil
}

func handle(r *appd.Request) (any, error) {
	switch r.Target() {
	case "activate":
		return nil, nil
	case "Hosts":
		return hosts()
	case "Screens":
		return screen()
	case "Asked":
		return asked(r)
	case "Needs":
		return needs(r)
	case "Lines":
		return lines()
	case "Holds":
		return appd.Holds(r.Condition().Subject != "")
	case "Book":
		return book(), nil
	case "Blocks":
		return allBlocks()
	case "MoreBlocks":
		return moreBlocks()
	case "Pieces":
		return starterPieces()
	case "Cards":
		return cards()
	case "HeadedBlocks":
		return headedBlocks()
	case "NoComparison":
		return Show(Text("Emma").Show(Equals("shelf", nil)))
	case "DrawEach":
		return drawEach(r)
	case "Html":
		return appd.Page("<p>é</p>")
	case "Text":
		return appd.Text("text/css", "a{}", "max-age=60")
	case "GoesOn":
		return appd.GoingOn("application/json", "", "7")
	case "Hidden":
		return Hide()
	case "Addresses":
		of := func(path string, names map[string]string) any {
			said, err := appd.Address(path, names)
			if err != nil {
				return why(err)
			}
			return said
		}
		return appd.OK(list{
			of("/authors/:author/books/:id?by=:author&at=12:30&none=:none", map[string]string{"author": "Ada/B é+%?", "id": "{id}", "none": ""}),
			of("/a:b/:n/", map[string]string{"n": "7"}), of("/:n", map[string]string{"n": ".."}), of("/:n/x", map[string]string{"n": ""}), of("/:n", nil),
		})
	case "Refuses":
		return nil, appd.Refuse(409, "sold out")
	case "SaysMore":
		return nil, appd.Refuse(422, "that does <not> work").At("due", "Not before today").At("reader.email", "Not an é-mail address").Why("too-soon")
	case "Because", "Breaks":
		what := "missing"
		if r.Entrypoint == "Breaks" {
			what = "broken"
		}
		_, err := appd.Call[any]("stock", what)
		var e *appd.Error
		errors.As(err, &e)
		return nil, e.At("n", "Not this one").Why("gone")
	case "Itself":
		return appd.Own[any]("Shelf", "drawn", "north", map[string]any{"é": 1})
	case "Relays":
		return appd.HandOn(r, "board", must(appd.Entries("board", "note"))[0], "draw")
	case "HandsOn":
		return appd.Call[any]("stock", "extend")
	case "Renames":
		_, err := appd.Call[any]("stock", "extend")
		return nil, appd.Rename(appd.Rename(err, "due", "until"), "reader", "borrower")
	case "Adds":
		_, err := appd.Call[any]("stock", "extend")
		var e *appd.Error
		errors.As(err, &e)
		return nil, e.At("n", "Not this one").At("due", "Not on a Sunday").Why("closed")
	case "Lacks":
		return r.HTTP().Int("n")
	case "Fails":
		return appd.Call[any]("stock", "broken")
	case "Passes":
		return appd.Call[any]("stock", "missing")
	case "entity:bag":
		if r.Method == "add" {
			return kept(r)
		}
	}
	return appd.Unknown(r)
}
