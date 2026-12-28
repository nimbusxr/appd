package us.nimbusxr.appd.ui

import android.graphics.BitmapFactory
import android.util.Base64
import android.util.LruCache
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.role
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import us.nimbusxr.appd.Shell
import us.nimbusxr.appd.get
import us.nimbusxr.appd.blocks.Theme
import us.nimbusxr.appd.text
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import okhttp3.Cache
import okhttp3.OkHttpClient
import okhttp3.Request
import java.io.File

/**
 * The colours everything here is drawn with: the application's own words for them, and where it says nothing, these. Each is one for
 * light and one for dark. What reads one is drawn again when it is another.
 */
object Look {
    val ink get() = of("ink")
    val soft get() = of("soft")
    val faint get() = of("faint")
    val line get() = of("line")
    val wash get() = of("wash")
    /** What everything stands on, and letters on [ink]. */
    val paper get() = of("paper")
    val signal get() = of("signal")
    val good get() = of("good")
    /** Letters on the accent: black or white, whichever is read better there. */
    val onAccent get() = of("onAccent")
    val made get() = of("made")
    val way = Color(0xFF1D6FF2)

    /** What they go by just now. */
    internal var theme by mutableStateOf(theme(Shell()))
    internal var dark by mutableStateOf(false)
    internal fun of(word: String): Color = theme.color(word, dark) ?: Color.Transparent

    /** By the names building blocks have for them (as this library's stylesheet on the web). */
    internal fun theme(shell: Shell) = Theme(JsonObject(Words + (if (shell.accent.isEmpty()) emptyMap() else mapOf("accent" to JsonPrimitive(shell.accent))) + (shell.theme as? JsonObject).orEmpty()))
    private val Words get() = mapOf(
        "ink" to "light-dark(#111111, #f4f3f0)", "soft" to "light-dark(#6a6a6a, #a3a09a)", "faint" to "light-dark(#9a9a9a, #7f7c76)", "line" to "light-dark(#e8e6e3, #34322d)",
        "wash" to "light-dark(#f5f4f2, #201f1c)", "paper" to "light-dark(#ffffff, #141412)", "signal" to "light-dark(#e4002b, #ec2f4b)", "good" to "light-dark(#0a7a4b, #4cc38a)",
        "info" to "light-dark(#1d4ed8, #7ea2ff)", "accent" to "light-dark(#111111, #f4f3f0)", "made" to "light-dark(#0b3b8c, #a9c1ff)",
    ).mapValues { JsonPrimitive(it.value) }

    /** The ground and the words of a tone: "good", "warn", "info", "loud". */
    fun tone(name: String): Pair<Color, Color> = when (name) {
        "good" -> if (dark) Color(0xFF12301F) to Color(0xFF8FE0B4) else Color(0xFFE7F5EE) to Color(0xFF075E3A)
        "warn" -> if (dark) Color(0xFF38260D) to Color(0xFFF7C078) else Color(0xFFFFF4E5) to Color(0xFF8A4B08)
        "info" -> if (dark) Color(0xFF1A2542) to Color(0xFFA9C1FF) else Color(0xFFEEF3FF) to Color(0xFF1E3A8A)
        "loud" -> signal to Color.White
        else -> wash to ink
    }

    internal val foot = TextStyle(fontSize = 13.sp, lineHeight = 18.sp)
    internal val sub = TextStyle(fontSize = 15.sp, lineHeight = 21.sp)
    internal val body = TextStyle(fontSize = 17.sp, lineHeight = 24.sp)
}

/** A colour as a description writes it: "#d9cdbd". */
fun color(hex: String): Color = hex.trim('#', ' ').takeIf { it.length == 6 }?.toLongOrNull(16)?.let { Color(0xFF000000 or it) } ?: Color(0xFFD9DEE6)

/** Lines on a 24 by 24 square. An application adds its own by name. */
internal val Icons = mapOf(
    "home" to "M4 11l8-7 8 7M6 10v9h12v-9", "grid" to "M4 4h7v7H4zM13 4h7v7h-7zM4 13h7v7H4zM13 13h7v7h-7z",
    "user" to "M12 12a4 4 0 1 0 0 -8a4 4 0 0 0 0 8zM4 20c1.5-4 4.5-5 8-5s6.5 1 8 5", "box" to "M3 8l9-4 9 4v9l-9 4-9-4zM3 8l9 4 9-4M12 12v9",
    "scan" to "M4 8V5a1 1 0 0 1 1 -1h3M16 4h3a1 1 0 0 1 1 1v3M20 16v3a1 1 0 0 1 -1 1h-3M8 20H5a1 1 0 0 1 -1 -1v-3M4 12h16", "check" to "M5 12l5 5 9-10",
    "cloud" to "M7 18a4 4 0 0 1 -0.5 -7.97A5.5 5.5 0 0 1 17 8.5a4.5 4.5 0 0 1 0.5 9H15M4 4l16 16", "alert" to "M12 3a9 9 0 1 0 0 18a9 9 0 0 0 0 -18zM12 7.5v5.5M12 16.400v0.1",
    "map" to "M9 4L3 6v14l6-2 6 2 6-2V4l-6 2zM9 4v14M15 6v14", "pin" to "M12 21s7-6.2 7-11a7 7 0 1 0 -14 0c0 4.8 7 11 7 11zM12 12.5a2.5 2.5 0 1 0 0 -5a2.5 2.5 0 0 0 0 5z",
    "back" to "M15 5l-7 7 7 7", "next" to "M5 12h14M13 6l6 6-6 6", "plus" to "M12 6v12M6 12h12", "minus" to "M6 12h12",
)

/** The application's mark, as it gave it, on its colour; the brand's first letter when it gave none. */
@Composable
internal fun Mark(color: Color, brand: String, picture: String) {
    val drawn = remember(picture) {
        val at = picture.indexOf(',')
        if (at < 0) null else runCatching { Base64.decode(picture.substring(at + 1), Base64.DEFAULT) }.getOrNull()?.let { BitmapFactory.decodeByteArray(it, 0, it.size) }?.asImageBitmap()
    }
    Box(Modifier.size(28.dp).clip(RoundedCornerShape(8.dp)).background(color).clearAndSetSemantics { }, Alignment.Center) {
        if (drawn != null) androidx.compose.foundation.Image(drawn, null, Modifier.size(28.dp)) else Text(brand.take(1).uppercase(), color = Look.onAccent, fontSize = 16.sp, fontWeight = FontWeight.Bold)
    }
}

/** Pictures, as they came from where the application keeps them: some in memory, more on disk. */
private object Pictures {
    val here = object : LruCache<String, ImageBitmap>(48 * 1024 * 1024) { override fun sizeOf(key: String, value: ImageBitmap) = value.width * value.height * 4 }
    private var http: OkHttpClient? = null
    private fun http(dir: File) = synchronized(this) { http ?: OkHttpClient.Builder().cache(Cache(File(dir, "appd-pictures"), 64L * 1024 * 1024)).build().also { http = it } }

    suspend fun get(url: String, dir: File): ImageBitmap? = here.get(url) ?: withContext(Dispatchers.IO) {
        runCatching { http(dir).newCall(Request.Builder().url(url).build()).execute().use { if (it.isSuccessful) it.body?.byteStream()?.let(BitmapFactory::decodeStream)?.asImageBitmap() else null } }.getOrNull()
    }?.also { here.put(url, it) }
}

/** A picture: its tint at once, the picture over it when it has arrived, in a size that suits the room it has. */
@Composable
fun Shot(picture: JsonElement, modifier: Modifier = Modifier, ratio: Float? = null, large: Boolean = false, quiet: Boolean = false) {
    val key = picture["key"].text; val alt = picture["alt"].text; val media = LocalMedia.current
    val url = if (key.isEmpty() || media.isEmpty()) null else "$media/$key-${if (large) 1280 else 640}.webp"
    val dir = LocalContext.current.cacheDir
    var drawn by remember(url) { mutableStateOf(url?.let { Pictures.here.get(it) }) }
    val shown = remember(url) { Animatable(if (drawn != null) 1f else 0f) }
    LaunchedEffect(url) { if (url != null && drawn == null) { drawn = Pictures.get(url, dir); if (drawn != null) shown.animateTo(1f, tween(300)) } }
    val tint = picture["tint"].text
    Box((if (ratio != null) modifier.aspectRatio(ratio) else modifier).clipToBounds().background(if (tint.isEmpty()) Look.wash else color(tint)).clearAndSetSemantics { if (!quiet && alt.isNotEmpty()) { contentDescription = alt; role = Role.Image } }) {
        drawn?.let { androidx.compose.foundation.Image(it, null, Modifier.matchParentSize(), contentScale = ContentScale.Crop, alpha = shown.value) }
    }
}
