@file:OptIn(UnsafeWasmMemoryApi::class, ExperimentalWasmInterop::class)

package appd

import kotlin.wasm.ExperimentalWasmInterop
import kotlin.wasm.WasmImport
import kotlin.wasm.unsafe.UnsafeWasmMemoryApi
import kotlin.wasm.unsafe.withScopedMemoryAllocator

@WasmImport("appd", "input_len") private external fun inputLen(): Int
@WasmImport("appd", "input_read") private external fun inputRead(at: Int)
@WasmImport("appd", "output") private external fun output(at: Int, length: Int)
@WasmImport("appd", "call") private external fun hostCall(at: Int, length: Int): Int
@WasmImport("appd", "result_read") private external fun resultRead(at: Int)

private fun read(length: Int, from: (Int) -> Unit): String = if (length == 0) "" else withScopedMemoryAllocator { memory ->
    val at = memory.allocate(length)
    from(at.address.toInt())
    ByteArray(length) { (at + it).loadByte() }.decodeToString()
}

private fun <T> written(text: String, to: (Int, Int) -> T): T = withScopedMemoryAllocator { memory ->
    val bytes = text.encodeToByteArray()
    val at = memory.allocate(bytes.size)
    bytes.forEachIndexed { i, b -> (at + i).storeByte(b) }
    to(at.address.toInt(), bytes.size)
}

internal fun input(): String = read(inputLen(), ::inputRead)
internal fun output(text: String) = written(text, ::output)
internal fun exchange(question: String): String = read(written(question, ::hostCall), ::resultRead)
