//go:build !wasm

package appd

// Host answers what a component asks of appd where there is none: in a test on your own machine.
// It is given the request as JSON, and answers {"ok": …} or {"error": {"message": …}}.
var Host = func(question []byte) []byte {
	return []byte(`{"error":{"message":"no appd here: a test says what it answers, by setting appd.Host"}}`)
}

func exchange(question []byte) []byte { return Host(question) }

// Ask has the component handle one request, as appd would: for a test.
func Ask(request []byte) []byte { return answer(request) }
