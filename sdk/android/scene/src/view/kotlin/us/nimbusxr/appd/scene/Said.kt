package us.nimbusxr.appd.scene

/** What was said of something, as maps, lists, numbers and texts, whoever read it. What is not there is null, empty or nothing, and never an error. */
@JvmInline
internal value class Said(val it: Any?) {
    operator fun get(name: String) = Said((it as? Map<*, *>)?.get(name))
    fun has(name: String) = (it as? Map<*, *>)?.containsKey(name) == true
    val isNull get() = it == null
    val list get() = (it as? List<*>).orEmpty().map(::Said)
    val number get() = (it as? Number)?.toDouble()
    val text get() = it as? String ?: ""
}
