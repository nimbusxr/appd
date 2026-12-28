import Flutter
import UIKit

/// The SDK's map in a place that Flutter gives it, for `lib/appd_map.dart`. (`MapView.swift` is the SDK's own file.)
public class AppdMapPlugin: NSObject, FlutterPlugin, FlutterPlatformViewFactory {
    private let to: FlutterBinaryMessenger
    init(_ to: FlutterBinaryMessenger) { self.to = to }

    public static func register(with registrar: FlutterPluginRegistrar) { registrar.register(AppdMapPlugin(registrar.messenger()), withId: "appd/map") }
    public func createArgsCodec() -> FlutterMessageCodec & NSObjectProtocol { FlutterStandardMessageCodec.sharedInstance() }
    public func create(withFrame frame: CGRect, viewIdentifier id: Int64, arguments said: Any?) -> FlutterPlatformView { Shown(to, id, said) }

    private final class Shown: NSObject, FlutterPlatformView {
        private let map = MapView(), way: FlutterMethodChannel

        init(_ to: FlutterBinaryMessenger, _ id: Int64, _ said: Any?) {
            way = FlutterMethodChannel(name: "appd/map/\(id)", binaryMessenger: to)
            super.init()
            map.moved = { [way] all in way.invokeMethod("moved", arguments: FlutterStandardTypedData(float64: all.withUnsafeBytes { Data($0) })) }
            way.setMethodCallHandler { [weak self] call, result in self?.says(call.arguments); result(nil) }
            // (The other side listens as soon as this view is made.)
            DispatchQueue.main.async { [weak self] in self?.says(said) }
        }
        /// The zoom, the middle, and then every place: numbers only.
        private func says(_ said: Any?) {
            guard let all = (said as? FlutterStandardTypedData)?.data.withUnsafeBytes({ Array($0.bindMemory(to: Double.self)) }), all.count > 2 else { return }
            map.takes(center: Array(all[1...2]), zoom: all[0], places: Array(all[3...]))
        }
        func view() -> UIView { map }
        deinit { way.setMethodCallHandler(nil) }
    }
}
