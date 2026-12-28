// A component in Go, with the SDK: standard library and all.
package main

import (
	"fmt"
	"math/rand/v2"
	"time"

	appd "github.com/nimbusxr/appd/sdk/go"
)

func init() { appd.Handle(handle) }
func main() {}

func handle(r *appd.Request) (any, error) {
	switch r.Target() {
	case "entity:tally":
		n := appd.Get[int]("n")
		if r.Method == "add" {
			n++
			appd.Put("n", n)
		}
		return n, nil
	case "Add":
		return tally(r, "add", 201)
	case "Get":
		return tally(r, "get", 200)
	}
	return appd.Unknown(r)
}

func tally(r *appd.Request, method string, status int) (any, error) {
	id := r.HTTP().Param("id")
	n, err := appd.Entity[int]("tally", id, method)
	if err != nil {
		return nil, err
	}
	fmt.Println(method, id)
	return appd.Respond(status, map[string]any{"language": "go", "id": id, "count": n, "at": time.Now().UnixMilli(), "dice": rand.IntN(6) + 1})
}
