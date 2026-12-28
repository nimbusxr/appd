import Flutter
import UIKit

/// The SDK's view in three dimensions in a place that Flutter gives it, for `lib/appd_scene.dart`. (The other files here are the SDK's own.)
public class AppdScenePlugin: NSObject, FlutterPlugin, FlutterPlatformViewFactory {
    private let to: FlutterBinaryMessenger
    init(_ to: FlutterBinaryMessenger) { self.to = to }

    public static func register(with registrar: FlutterPluginRegistrar) { registrar.register(AppdScenePlugin(registrar.messenger()), withId: "appd/scene") }
    public func createArgsCodec() -> FlutterMessageCodec & NSObjectProtocol { FlutterStandardMessageCodec.sharedInstance() }
    public func create(withFrame frame: CGRect, viewIdentifier id: Int64, arguments said: Any?) -> FlutterPlatformView { Shown(to, id, said) }

    private final class Shown: NSObject, FlutterPlatformView {
        private let scene = SceneView(), way: FlutterMethodChannel
        private var things = NSDictionary()

        init(_ to: FlutterBinaryMessenger, _ id: Int64, _ said: Any?) {
            way = FlutterMethodChannel(name: "appd/scene/\(id)", binaryMessenger: to)
            super.init()
            // (The fingers are Flutter's.)
            scene.isUserInteractionEnabled = false
            scene.pressed = { [way] in way.invokeMethod("pressed", arguments: $0) }
            scene.cannot = { [way] in way.invokeMethod("cannot", arguments: nil) }
            scene.moved = { [way] all in way.invokeMethod("moved", arguments: FlutterStandardTypedData(float64: all.withUnsafeBytes { Data($0) })) }
            way.setMethodCallHandler { [weak self] call, result in
                let numbers = (call.arguments as? FlutterStandardTypedData)?.data.withUnsafeBytes { Array($0.bindMemory(to: Double.self)) } ?? []
                switch call.method {
                case "says": self?.says(call.arguments)
                case "goes": self?.scene.goes(turn: numbers[0], tilt: numbers[1], near: numbers[2], now: numbers[3] != 0)
                case "presses": self?.scene.presses(CGPoint(x: numbers[0], y: numbers[1]))
                default: break
                }
                result(nil)
            }
            // (The other side listens as soon as this view is made.)
            DispatchQueue.main.async { [weak self] in self?.says(said) }
        }
        /// Without `scene` it is the one that was said before.
        private func says(_ said: Any?) {
            guard let all = said as? NSDictionary, let colors = all["colors"] as? [String: NSNumber] else { return }
            things = all["scene"] as? NSDictionary ?? things
            scene.takes(things, chosen: all["chosen"] as? String, still: all["still"] as? Bool ?? false) { word in
                let it = colors[word]?.intValue ?? 0, part = { (at: Int) in CGFloat(it >> at & 255) / 255 }
                return UIColor(red: part(16), green: part(8), blue: part(0), alpha: part(24))
            }
        }
        func view() -> UIView { scene }
        deinit { way.setMethodCallHandler(nil) }
    }
}
