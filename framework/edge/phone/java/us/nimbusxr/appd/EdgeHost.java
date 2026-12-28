package us.nimbusxr.appd;

import android.content.ComponentCallbacks2;
import android.content.Context;
import android.content.res.Configuration;
import android.util.Log;
import java.io.File;
import org.json.JSONException;
import org.json.JSONObject;

/** The edge host in an app on Android, whatever that is written with. The library looks for this class by its name (framework/edge/src/ffi.rs). */
public final class EdgeHost {
    /** Whether the app was built with one for this phone's processor. */
    static boolean carried;
    private static boolean listens;
    static {
        try { System.loadLibrary("appd_edge"); carried = true; } catch (UnsatisfiedLinkError none) { Log.w("appd", "this app has no node: " + none.getMessage()); }
    }

    /** Starts a node, and says which loopback port it listens on; -1 where it cannot. */
    public static int starts(Context context, String config) {
        if (!carried) return -1;
        listen(context.getApplicationContext());
        // What it compiles is kept where the system empties the folder when it has another version of the app, or is another itself.
        try { return start(context, new JSONObject(config).put("caches", new File(context.getCodeCacheDir(), "edge").getPath()).put("remembers", true).toString()); }
        catch (JSONException none) { return -1; }
    }

    /** What the nodes remember of what components said goes when the system wants memory back. It is made again when somebody looks. */
    private static synchronized void listen(Context app) {
        if (listens) return;
        listens = true;
        app.registerComponentCallbacks(new ComponentCallbacks2() {
            @Override public void onTrimMemory(int level) { if (wants(level)) forget(); }
            @Override public void onLowMemory() { }
            @Override public void onConfigurationChanged(Configuration to) { }
        });
    }
    /** Is memory wanted back? Not because the app is merely out of sight: whoever comes back in a moment finds all as quick as it was. */
    static boolean wants(int level) {
        return level >= ComponentCallbacks2.TRIM_MEMORY_BACKGROUND || level >= ComponentCallbacks2.TRIM_MEMORY_RUNNING_LOW && level < ComponentCallbacks2.TRIM_MEMORY_UI_HIDDEN;
    }

    private static native int start(Context context, String config);
    private static native void forget();
}
