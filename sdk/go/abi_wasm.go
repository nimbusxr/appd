//go:build wasm

package appd

import "unsafe"

//go:wasmimport appd input_len
func inputLen() uint32

//go:wasmimport appd input_read
func inputRead(at unsafe.Pointer)

//go:wasmimport appd output
func output(at unsafe.Pointer, length uint32)

//go:wasmimport appd call
func hostCall(at unsafe.Pointer, length uint32) uint32

//go:wasmimport appd result_read
func resultRead(at unsafe.Pointer)

func exchange(question []byte) []byte {
	said := make([]byte, hostCall(unsafe.Pointer(&question[0]), uint32(len(question))))
	if len(said) > 0 {
		resultRead(unsafe.Pointer(&said[0]))
	}
	return said
}

//go:wasmexport appd_handle
func appdHandle() {
	in := make([]byte, inputLen())
	if len(in) > 0 {
		inputRead(unsafe.Pointer(&in[0]))
	}
	out := answer(in)
	output(unsafe.Pointer(&out[0]), uint32(len(out)))
}
