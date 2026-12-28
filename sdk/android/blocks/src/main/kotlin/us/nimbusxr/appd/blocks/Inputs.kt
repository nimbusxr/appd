package us.nimbusxr.appd.blocks

import android.graphics.BitmapFactory
import android.util.Base64
import android.util.LruCache
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Image
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.DatePicker
import androidx.compose.material3.DatePickerDialog
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Slider
import androidx.compose.material3.SliderDefaults
import androidx.compose.material3.Switch
import androidx.compose.material3.SwitchDefaults
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.rememberDatePickerState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.autofill.ContentDataType
import androidx.compose.ui.autofill.ContentType
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.layout.layout
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDataType
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.contentType
import androidx.compose.ui.semantics.error
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.text.input.VisualTransformation
import us.nimbusxr.appd.get
import us.nimbusxr.appd.isNull
import us.nimbusxr.appd.isTrue
import us.nimbusxr.appd.list
import us.nimbusxr.appd.number
import us.nimbusxr.appd.text
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonPrimitive
import okhttp3.Cache
import okhttp3.OkHttpClient
import okhttp3.Request
import java.io.File
import java.time.Instant
import java.time.LocalDate
import java.time.ZoneOffset
import java.time.format.DateTimeFormatter
import java.time.format.FormatStyle
import kotlin.math.roundToInt

/** Something to type, or a day to choose. Its label is heard; who wants it seen puts a text over it. */
@Composable
internal fun Typed(block: Block, letters: Letters, around: Around) {
    val stage = around.stage; val entries = stage.entries; val name = block.name.orEmpty(); val kind = block.it["kind"].text; val value = entries.value(name); val refused = stage.refusal(name)
    val hidden = kind == "password" || kind == "pin"
    val spoken = Modifier.semantics {
        contentDescription = block.label; if (refused != null) error(refused)
        // What a password manager goes by. A PIN is none that this device should keep: whoever comes next may be somebody else.
        when (kind) { "email" -> contentType = ContentType.Username + ContentType.EmailAddress; "password" -> contentType = ContentType.Password; "pin", "digits" -> contentDataType = ContentDataType.None }
    }
    if (kind == "date") return Day(value.text, letters, around, spoken, block.it["placeholder"].text) { entries.put(name, JsonPrimitive(it), stage.panel, typed = true); stage.press(block.press) }
    // As it is typed: "3." is no number yet, and must stay there all the same.
    // What is hidden is written down nowhere, not even until the phone is turned.
    var text by if (hidden) remember { mutableStateOf(value.text) } else rememberSaveable { mutableStateOf(value.text) }
    LaunchedEffect(value) { if (!same(read(text, kind, value), value)) text = value.text }
    BasicTextField(
        text, { text = it; val was = entries.value(name); val now = read(it, kind, was); if (!same(now, was)) entries.put(name, now, stage.panel, typed = true) },
        spoken.onFocusChanged { if (it.isFocused) entries.typing = name else if (entries.typing == name) entries.typing = null },
        textStyle = letters.style(around), singleLine = kind != "long", cursorBrush = SolidColor(stage.theme.color("accent", around.dark) ?: Color.Black),
        visualTransformation = if (hidden) PasswordVisualTransformation() else VisualTransformation.None,
        keyboardOptions = KeyboardOptions(
            autoCorrectEnabled = !hidden && kind != "email" && kind != "digits", imeAction = if (kind == "long") ImeAction.Default else ImeAction.Done,
            keyboardType = when (kind) { "email" -> KeyboardType.Email; "number" -> KeyboardType.Decimal; "password" -> KeyboardType.Password; "pin" -> KeyboardType.NumberPassword; "digits" -> KeyboardType.Number; else -> KeyboardType.Text },
        ),
        keyboardActions = KeyboardActions { stage.focus(); if (!block.press.isNull) stage.press(block.press) },
        decorationBox = { field ->
            Box(propagateMinConstraints = true) {
                if (text.isEmpty()) BasicText(block.it["placeholder"].text, style = letters.style(around).copy(color = stage.theme.color("soft", around.dark) ?: Color.Gray))
                field()
            }
        },
    )
}
/**
 * What it has once this stands in it (the cases: sdk/schemas/typed.json). A number is one as soon as it can be read as one, "3." too, and a comma is a point; but "1,000" is a thousand
 * to one person and one to another. That, a word and nothing at all stay as they were typed. (A field that has nothing and stands empty was emptied by nobody: a press did it.)
 */
internal fun read(text: String, kind: String, was: JsonElement): JsonElement = when {
    text.isEmpty() && was.isNull -> JsonNull
    kind == "number" && NUMBER.matches(text.trim()) -> JsonPrimitive(text.trim().replace(',', '.').toDouble())
    else -> JsonPrimitive(text)
}
private val NUMBER = Regex("(?![-+]?[1-9][0-9]{0,2},[0-9]{3}$)[-+]?([0-9]+([.,][0-9]*)?|[.,][0-9]+)")

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun Day(value: String, letters: Letters, around: Around, modifier: Modifier, placeholder: String, choose: (String) -> Unit) {
    var open by remember { mutableStateOf(false) }; val day = runCatching { LocalDate.parse(value) }.getOrNull()
    BasicText(day?.let { DateTimeFormatter.ofLocalizedDate(FormatStyle.MEDIUM).format(it) } ?: placeholder, modifier.clickable(role = Role.Button) { open = true }, style = letters.style(around))
    if (!open) return
    val state = rememberDatePickerState(initialSelectedDateMillis = (day ?: LocalDate.now()).atStartOfDay(ZoneOffset.UTC).toInstant().toEpochMilli())
    val words = LocalContext.current
    DatePickerDialog({ open = false }, { TextButton({ open = false; state.selectedDateMillis?.let { choose(Instant.ofEpochMilli(it).atZone(ZoneOffset.UTC).toLocalDate().toString()) } }) { Text(words.getString(android.R.string.ok)) } },
        dismissButton = { TextButton({ open = false }) { Text(words.getString(android.R.string.cancel)) } }) { DatePicker(state) }
}

/** A switch, a slider, or one of several. */
@Composable
internal fun Chosen(block: Block, letters: Letters, around: Around) {
    val stage = around.stage; val it = block.it; val name = block.name.orEmpty(); val now = stage.entries.value(name)
    val spoken = Modifier.semantics { contentDescription = block.label }; val accent = stage.theme.color("accent", around.dark) ?: Color.Unspecified; val on = stage.theme.color("onAccent", around.dark) ?: Color.Unspecified
    fun choose(value: JsonElement) { stage.entries.put(name, value, stage.panel); if (!block.press.isNull) stage.press(block.press) }
    when (block.kind) {
        Kind.Switch -> Switch(now.isTrue, { choose(JsonPrimitive(it)) }, spoken, colors = SwitchDefaults.colors(checkedTrackColor = accent, checkedThumbColor = on))
        Kind.Slider -> {
            val least = it["min"].number ?: 0.0; val most = maxOf(it["max"].number ?: 100.0, least + 0.001); val step = it["step"].number ?: ((most - least) / 100)
            // It moves with the finger, and asks once it is let go.
            Slider((now.number ?: least).coerceIn(least, most).toFloat(), { stage.entries.put(name, JsonPrimitive(least + ((it - least) / step).roundToInt() * step), stage.panel) }, spoken,
                valueRange = least.toFloat()..most.toFloat(), onValueChangeFinished = { if (!block.press.isNull) stage.press(block.press) }, colors = SliderDefaults.colors(thumbColor = accent, activeTrackColor = accent, inactiveTrackColor = accent.copy(alpha = 0.24f), inactiveTickColor = accent, activeTickColor = on))
        }
        else -> {
            var open by remember { mutableStateOf(false) }; val options = it["options"].list
            Box {
                BasicText((options.firstOrNull { same(it["value"], now) }?.get("label")?.text ?: "…") + "  ▾", spoken.clickable(role = Role.DropdownList) { open = true }, style = letters.style(around).copy(color = accent))
                DropdownMenu(open, { open = false }) { for (one in options) DropdownMenuItem({ Text(one["label"].text) }, { open = false; choose(one["value"]) }) }
            }
        }
    }
}

/** A picture, from where the application keeps its own or from anywhere. */
@Composable
internal fun Picture(it: JsonElement, media: String) {
    val source = it["source"].text; val url = if (':' in source) source else "$media/$source-1280.webp"; val dir = LocalContext.current.cacheDir
    var drawn by remember(url) { mutableStateOf(Pictures.here.get(url)) }; val shown = remember(url) { Animatable(if (drawn != null) 1f else 0f) }
    LaunchedEffect(url) { if (drawn == null) { drawn = Pictures.get(url, dir); if (drawn != null) shown.animateTo(1f, tween(200)) } }
    val scale = when (it["fit"].text) { "contain" -> ContentScale.Fit; "fill" -> ContentScale.FillBounds; else -> ContentScale.Crop }
    val picture = drawn
    // Where nothing says how tall it is, it is as tall as the picture is for its width.
    if (picture == null) Spacer(Modifier) else Image(picture, null, Modifier.layout { image, room ->
        val high = if (room.hasBoundedHeight) room.maxHeight else room.maxWidth * picture.height / picture.width
        image.measure(Constraints.fixed(room.maxWidth, high)).let { layout(it.width, it.height) { it.place(0, 0) } }
    }, contentScale = scale, alignment = Alignment.Center, alpha = shown.value)
}
private object Pictures {
    val here = object : LruCache<String, ImageBitmap>(48 * 1024 * 1024) { override fun sizeOf(key: String, value: ImageBitmap) = value.width * value.height * 4 }
    private var http: OkHttpClient? = null
    private fun http(dir: File) = synchronized(this) { http ?: OkHttpClient.Builder().cache(Cache(File(dir, "appd-blocks"), 64L * 1024 * 1024)).build().also { http = it } }

    suspend fun get(url: String, dir: File): ImageBitmap? = here.get(url) ?: withContext(Dispatchers.IO) {
        // One that is written into the page itself.
        if (url.startsWith("data:")) return@withContext runCatching { Base64.decode(url.substringAfter("base64,"), Base64.DEFAULT).let { BitmapFactory.decodeByteArray(it, 0, it.size) }?.asImageBitmap() }.getOrNull()
        runCatching { http(dir).newCall(Request.Builder().url(url).build()).execute().use { if (it.isSuccessful) it.body?.byteStream()?.let(BitmapFactory::decodeStream)?.asImageBitmap() else null } }.getOrNull()
    }?.also { here.put(url, it) }
}
