package us.nimbusxr.appd

import android.Manifest.permission.ACCESS_COARSE_LOCATION
import android.Manifest.permission.ACCESS_FINE_LOCATION
import android.annotation.SuppressLint
import android.content.Context
import android.content.pm.PackageManager
import android.location.LocationListener
import android.location.LocationManager
import android.location.LocationRequest
import android.os.Build

/** Where the device is, told as it moves. */
internal class Locator(private val context: Context) {
    private val manager = context.getSystemService(LocationManager::class.java)
    private var asking = false
    private var tell: (Double, Double) -> Unit = { _, _ -> }
    private val heard = LocationListener { tell(it.latitude, it.longitude) }

    /** Begins, if the person allows it. Whoever draws asks them (`AppdApp.View.wantsPlace`), and calls `AppdApp.placed`. */
    @SuppressLint("MissingPermission")
    fun start(tell: (Double, Double) -> Unit) {
        this.tell = tell
        if (asking || listOf(ACCESS_FINE_LOCATION, ACCESS_COARSE_LOCATION).none { context.checkSelfPermission(it) == PackageManager.PERMISSION_GRANTED }) return
        val fused = Build.VERSION.SDK_INT >= 31 && LocationManager.FUSED_PROVIDER in manager.allProviders
        val from = if (fused) LocationManager.FUSED_PROVIDER else listOf(LocationManager.GPS_PROVIDER, LocationManager.NETWORK_PROVIDER).firstOrNull { it in manager.allProviders } ?: return
        asking = true
        manager.getLastKnownLocation(from)?.let { tell(it.latitude, it.longitude) }
        // As well as it can: where in a room somebody stands, and not only in which street.
        if (fused) manager.requestLocationUpdates(from, LocationRequest.Builder(1000).setQuality(LocationRequest.QUALITY_HIGH_ACCURACY).setMinUpdateDistanceMeters(0.5f).build(), context.mainExecutor, heard)
        else manager.requestLocationUpdates(from, 1000, 0.5f, context.mainExecutor, heard)
    }

    fun stop() { if (asking) { asking = false; manager.removeUpdates(heard) } }
}
