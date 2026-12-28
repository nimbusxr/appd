import Flutter
import UIKit

/// The SDK's camera in a place that Flutter gives it, for `lib/appd_camera.dart`. (`CameraView.swift` is the SDK's own file.)
public class AppdCameraPlugin: NSObject, FlutterPlugin, FlutterPlatformViewFactory {
    private let to: FlutterBinaryMessenger
    init(_ to: FlutterBinaryMessenger) { self.to = to }

    public static func register(with registrar: FlutterPluginRegistrar) { registrar.register(AppdCameraPlugin(registrar.messenger()), withId: "appd/camera") }
    public func createArgsCodec() -> FlutterMessageCodec & NSObjectProtocol { FlutterStandardMessageCodec.sharedInstance() }
    public func create(withFrame frame: CGRect, viewIdentifier id: Int64, arguments said: Any?) -> FlutterPlatformView { Shown(to, id, said) }

    private final class Shown: NSObject, FlutterPlatformView {
        private let camera = CameraView(), way: FlutterMethodChannel

        init(_ to: FlutterBinaryMessenger, _ id: Int64, _ said: Any?) {
            way = FlutterMethodChannel(name: "appd/camera/\(id)", binaryMessenger: to)
            super.init()
            camera.formats = said as? [String]
            camera.found = { [way] in way.invokeMethod("found", arguments: $0) }
            way.setMethodCallHandler { [weak self] call, result in self?.camera.formats = call.arguments as? [String]; result(nil) }
            // (The other side listens as soon as this view is made.)
            CameraView.ask { [weak self] may in
                guard may else { self?.cannot(); return }
                self?.camera.begins { [weak self] in self?.cannot() }
            }
        }
        private func cannot() { way.invokeMethod("cannot", arguments: nil) }
        func view() -> UIView { camera }
        deinit { way.setMethodCallHandler(nil); let camera = camera; DispatchQueue.main.async { camera.ends() } }
    }
}
