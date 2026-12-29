import Flutter
import LocalAuthentication
import Security

/// What `../../lib/appd_phone.dart` asks of an iPhone.
public class AppdPhonePlugin: NSObject, FlutterPlugin {
    public static func register(with registrar: FlutterPluginRegistrar) {
        FlutterMethodChannel(name: "appd/phone", binaryMessenger: registrar.messenger()).setMethodCallHandler { call, result in
            switch call.method {
            case "about": result(["folder": folder, "says": says, "development": development ? "yes" : "", "id": (Bundle.main.bundleIdentifier ?? "app").lowercased()])
            case "visit":
                let said = call.arguments as? [String: String] ?? [:]
                guard let to = URL(string: said["to"] ?? "") else { return result(nil) }
                Task { @MainActor in result(await VisitWindow.open(to, back: said["back"] ?? "")) }
            // (iOS ends no app of which such a window is shown and brings somebody back to it afterwards.)
            case "came": result(nil)
            case "owner": owner(call.arguments as? String ?? "", result)
            default: result(FlutterMethodNotImplemented)
            }
        }
        let beside = registrar.messenger().makeBackgroundTaskQueue?()
        FlutterMethodChannel(name: "appd/safe", binaryMessenger: registrar.messenger(), codec: FlutterStandardMethodCodec.sharedInstance(), taskQueue: beside).setMethodCallHandler { call, result in
            switch call.method {
            case "read": result(read())
            case "write": result(write(call.arguments as? String ?? ""))
            default: result(FlutterMethodNotImplemented)
            }
        }
    }

    private static var folder: String {
        let all = FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask)[0]
        var edge = all.appendingPathComponent("edge"), values = URLResourceValues()
        // What a node has is in no backup: the origin has the records too, and on another phone nobody has signed in to the app yet.
        values.isExcludedFromBackup = true
        do {
            try FileManager.default.createDirectory(at: edge, withIntermediateDirectories: true)
            try edge.setResourceValues(values)
        } catch { NSLog("appd: %@ cannot be kept as it should: %@", edge.path, "\(error)") }
        return all.path
    }
    private static var says: String {
        let about = Bundle.main.infoDictionary
        return "\(about?["CFBundleDisplayName"] as? String ?? "app") for iOS \(about?["CFBundleShortVersionString"] as? String ?? "")".trimmingCharacters(in: .whitespaces)
    }

    /// In a simulator: nobody has one of those in their pocket.
    private static var development: Bool {
        #if targetEnvironment(simulator)
        true
        #else
        false
        #endif
    }

    // ---- the owner -------------------------------------------------------------------------------
    private static func owner(_ reason: String, _ result: @escaping FlutterResult) {
        let asks = LAContext(), known = asks.canEvaluatePolicy(.deviceOwnerAuthenticationWithBiometrics, error: nil)
        // Without these words iOS may end an app that asks all the same.
        if asks.biometryType == .faceID, (Bundle.main.object(forInfoDictionaryKey: "NSFaceIDUsageDescription") as? String ?? "").isEmpty { return result("none") }
        #if targetEnvironment(simulator)
        // A simulator has no owner, unless somebody enrolled a face for it.
        if !known { return result("yes") }
        #else
        _ = known
        #endif
        guard asks.canEvaluatePolicy(.deviceOwnerAuthentication, error: nil) else { return result("noLock") }
        asks.evaluatePolicy(.deviceOwnerAuthentication, localizedReason: reason) { yes, _ in DispatchQueue.main.async { result(yes ? "yes" : "no") } }
    }

    // ---- secrets ---------------------------------------------------------------------------------
    /// In this device's Keychain: no other app reads it, no backup carries it to another device, and it is there once the device has been unlocked
    /// since it started.
    private static let item: [CFString: Any] = [kSecClass: kSecClassGenericPassword, kSecAttrService: "appd", kSecAttrAccount: "flutter"]
    private static func read() -> Any {
        var kept: CFTypeRef?
        let asked = SecItemCopyMatching(item.merging([kSecReturnData: true]) { $1 } as CFDictionary, &kept)
        if asked == errSecItemNotFound { return "" }
        guard asked == errSecSuccess, let all = kept as? Data else { return refused(asked) }
        return String(decoding: all, as: UTF8.self)
    }
    private static func write(_ all: String) -> Any? {
        let value: [CFString: Any] = [kSecValueData: Data(all.utf8), kSecAttrAccessible: kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly]
        var put = SecItemUpdate(item as CFDictionary, value as CFDictionary)
        if put == errSecItemNotFound { put = SecItemAdd(item.merging(value) { $1 } as CFDictionary, nil) }
        return put == errSecSuccess ? nil : refused(put)
    }
    private static func refused(_ status: OSStatus) -> FlutterError {
        let why = SecCopyErrorMessageString(status, nil) as String? ?? "\(status)"
        NSLog("appd: the Keychain does not answer: %@", why)
        return FlutterError(code: "keychain", message: why, details: nil)
    }
}
