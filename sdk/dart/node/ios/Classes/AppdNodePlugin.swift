import Flutter
import UIKit

@_silgen_name("appd_edge_start")
private func appd_edge_start(_ config: UnsafePointer<CChar>) -> Int32
@_silgen_name("appd_edge_forget")
private func appd_edge_forget()

public class AppdNodePlugin: NSObject, FlutterPlugin {
    public static func register(with registrar: FlutterPluginRegistrar) {
        let beside = registrar.messenger().makeBackgroundTaskQueue?()
        FlutterMethodChannel(name: "appd/node", binaryMessenger: registrar.messenger(), codec: FlutterStandardMethodCodec.sharedInstance(), taskQueue: beside).setMethodCallHandler { call, result in
            guard call.method == "start", let config = call.arguments as? String else { return result(FlutterMethodNotImplemented) }
            result(Int(starts(config)))
        }
        // The system wants memory back: what the node remembers of what components said is made again when somebody looks.
        NotificationCenter.default.addObserver(forName: UIApplication.didReceiveMemoryWarningNotification, object: nil, queue: nil) { _ in appd_edge_forget() }
    }

    private static func starts(_ config: String) -> Int32 {
        guard var said = try? JSONSerialization.jsonObject(with: Data(config.utf8)) as? [String: Any] else { return -1 }
        // What it compiles is kept in no backup, and the system may empty the folder.
        said["caches"] = FileManager.default.urls(for: .cachesDirectory, in: .userDomainMask).first?.appendingPathComponent("edge").path
        said["remembers"] = true
        guard let all = try? JSONSerialization.data(withJSONObject: said) else { return -1 }
        return String(decoding: all, as: UTF8.self).withCString(appd_edge_start)
    }
}
