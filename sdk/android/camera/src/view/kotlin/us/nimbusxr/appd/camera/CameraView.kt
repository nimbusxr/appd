package us.nimbusxr.appd.camera

import android.annotation.SuppressLint
import android.content.Context
import android.hardware.display.DisplayManager
import android.os.Handler
import android.os.Looper
import android.os.SystemClock
import android.util.Size
import android.view.View
import android.widget.FrameLayout
import androidx.camera.core.CameraSelector
import androidx.camera.core.ImageAnalysis
import androidx.camera.core.ImageProxy
import androidx.camera.core.Preview
import androidx.camera.core.resolutionselector.ResolutionSelector
import androidx.camera.core.resolutionselector.ResolutionStrategy
import androidx.camera.lifecycle.ProcessCameraProvider
import androidx.camera.view.PreviewView
import androidx.core.content.ContextCompat
import androidx.lifecycle.LifecycleOwner
import com.google.zxing.BarcodeFormat
import com.google.zxing.BinaryBitmap
import com.google.zxing.DecodeHintType
import com.google.zxing.LuminanceSource
import com.google.zxing.MultiFormatReader
import com.google.zxing.PlanarYUVLuminanceSource
import com.google.zxing.common.HybridBinarizer
import java.util.concurrent.Executors

/** By the names that the web's Barcode Detection API has for them. */
private val Kinds = mapOf(
    "aztec" to BarcodeFormat.AZTEC, "codabar" to BarcodeFormat.CODABAR, "code_39" to BarcodeFormat.CODE_39, "code_93" to BarcodeFormat.CODE_93, "code_128" to BarcodeFormat.CODE_128,
    "data_matrix" to BarcodeFormat.DATA_MATRIX, "ean_8" to BarcodeFormat.EAN_8, "ean_13" to BarcodeFormat.EAN_13, "itf" to BarcodeFormat.ITF, "pdf417" to BarcodeFormat.PDF_417,
    "qr_code" to BarcodeFormat.QR_CODE, "upc_a" to BarcodeFormat.UPC_A, "upc_e" to BarcodeFormat.UPC_E,
)

/**
 * What the camera at the back sees, and what it reads there, as a view of Android's like any other: for whatever draws an app's screens and places a
 * view in them. (In Compose that is `CameraScanner`.) It has no word of blocks or components in it, and asks nobody whether it may: who shows it has
 * asked. Nothing in it can be pressed or heard.
 *
 * `found` is told each code once, and the same one again after another was read or it was out of sight for two seconds. What is set may be set at any time
 * and in any order, `begins` may come again after `ends`, and all of it is on the main thread.
 */
@SuppressLint("ViewConstructor")
class CameraView(context: Context) : FrameLayout(context) {
    /** Which kinds of code it reads, by the names that the web's Barcode Detection API has for them. All it can, where nobody says. */
    var formats: List<String>? = null
        set(now) { if (now != field) { field = now; reads = reader(now.orEmpty()) } }
    var found: (String) -> Unit = {}
    @Volatile private var reads = reader(emptyList())
    // (A texture and not a window behind the screen: what lies over it, and its corners, are drawn as everywhere.)
    private val view = PreviewView(context).apply { scaleType = PreviewView.ScaleType.FILL_CENTER; implementationMode = PreviewView.ImplementationMode.COMPATIBLE }
    private var off: () -> Unit = {}

    init { importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO_HIDE_DESCENDANTS; addView(view) }

    // The picture asks for its place once it has a size, and some that draw an app (React Native) do not hear that from inside a view.
    private val lays: Runnable? = Runnable { measure(MeasureSpec.makeMeasureSpec(width, MeasureSpec.EXACTLY), MeasureSpec.makeMeasureSpec(height, MeasureSpec.EXACTLY)); layout(left, top, right, bottom) }
    override fun requestLayout() { super.requestLayout(); lays?.let(::post) }

    /** Switches the camera on, for as long as its owner is on the screen, and until `ends`. `cannot`: there is none, or it does not start. */
    fun begins(owner: LifecycleOwner, cannot: () -> Unit) {
        ends()
        val aside = Executors.newSingleThreadExecutor(); val main = ContextCompat.getMainExecutor(context)
        var last = ""; var seen = 0L; var gone = false; var stops = {}
        off = { gone = true; stops(); aside.shutdown() }
        val asked = ProcessCameraProvider.getInstance(context)
        asked.addListener({
            if (gone) return@addListener
            val sees = Preview.Builder().build().also { it.surfaceProvider = view.surfaceProvider }
            // Fine enough for the many small squares of what one device shows another.
            val fine = ResolutionSelector.Builder().setResolutionStrategy(ResolutionStrategy(Size(1920, 1080), ResolutionStrategy.FALLBACK_RULE_CLOSEST_HIGHER_THEN_LOWER)).build()
            val looks = ImageAnalysis.Builder().setResolutionSelector(fine).build().also {
                it.setAnalyzer(aside) { frame ->
                    val reads = reads; val code = frame.use { sizes(it).firstNotNullOfOrNull { seen -> runCatching { reads.decodeWithState(BinaryBitmap(HybridBinarizer(seen))).text }.getOrNull() } }
                    if (code != null) main.execute {
                        if (gone) return@execute
                        val again = code == last && SystemClock.elapsedRealtime() - seen < 2000
                        last = code; seen = SystemClock.elapsedRealtime()
                        if (!again) found(code)
                    }
                }
            }
            // What it reads is to be the way up that the screen is, for a barcode is read along a line. Nobody else says so in an app that Android does not
            // begin anew when it is turned, as those of Flutter and React Native are. (The picture sees to that itself.)
            val screens = context.getSystemService(DisplayManager::class.java)
            val turned = object : DisplayManager.DisplayListener {
                override fun onDisplayChanged(which: Int) { view.display?.let { looks.targetRotation = it.rotation } }
                override fun onDisplayAdded(which: Int) {}
                override fun onDisplayRemoved(which: Int) {}
            }
            runCatching {
                val camera = asked.get().apply { unbindAll(); bindToLifecycle(owner, CameraSelector.DEFAULT_BACK_CAMERA, sees, looks) }
                screens.registerDisplayListener(turned, Handler(Looper.getMainLooper()))
                stops = { screens.unregisterDisplayListener(turned); camera.unbind(sees, looks) }
            }.onFailure { cannot() }
        }, main)
    }
    /** Switches it off. */
    fun ends() { off(); off = {} }

    private fun reader(formats: List<String>) = MultiFormatReader().apply {
        setHints(mapOf(DecodeHintType.TRY_HARDER to true, DecodeHintType.POSSIBLE_FORMATS to formats.mapNotNull(Kinds::get).ifEmpty { Kinds.values.toList() }))
    }
}

/**
 * What the camera saw, in greys, the way up the device is held (a barcode is read along a line):
 * as it is, then at half the size. The library sharpens each line before it reads it, and takes
 * the soft edge of a bar for a bar of its own; halved, such an edge is gone.
 */
private fun sizes(frame: ImageProxy): Sequence<LuminanceSource> = sequence {
    val plane = frame.planes[0]; val row = plane.rowStride
    val seen = ByteArray(plane.buffer.remaining()).also { plane.buffer.get(it) }
    val lying = frame.imageInfo.rotationDegrees % 180 != 0
    val wide = if (lying) frame.height else frame.width; val high = if (lying) frame.width else frame.height
    val grey = ByteArray(wide * high)
    for (y in 0 until high) for (x in 0 until wide) grey[y * wide + x] = seen[if (lying) (wide - 1 - x) * row + y else y * row + x]
    yield(PlanarYUVLuminanceSource(grey, wide, high, 0, 0, wide, high, false))
    val less = wide / 2; val lower = high / 2
    val half = ByteArray(less * lower)
    for (y in 0 until lower) for (x in 0 until less) {
        val at = 2 * (y * wide + x)
        half[y * less + x] = (((grey[at].toInt() and 255) + (grey[at + 1].toInt() and 255) + (grey[at + wide].toInt() and 255) + (grey[at + wide + 1].toInt() and 255)) / 4).toByte()
    }
    yield(PlanarYUVLuminanceSource(half, less, lower, 0, 0, less, lower, false))
}
