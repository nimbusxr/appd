/// The phone an app runs on, for [AppdApp]: its files, its safe place for secrets and its owner.
///
///     final phone = await Phone.open(), app = AppdApp(at, device: phone.device)..owner = Phone.owner;
library;

import 'dart:io';

import 'package:appd/appd.dart';
import 'package:flutter/services.dart';

final class Phone {
  const Phone._(this.device, this.folder, this.says, this.development);
  /// Whoever is signed in, and the key of a node, are in the Keychain, or sealed with a key that is in the Keystore. The rest is in [folder].
  final Device device;
  /// Where the app may keep what is its own, and what the phone calls this app, "Library for iOS 1.0": both for [Node.start].
  final String folder, says;
  /// The app is being developed: it runs in a simulator, or was built to be debugged. A link may say more to it ([FromLink]).
  final bool development;

  static const _way = MethodChannel('appd/phone');
  static Future<Phone> open() async {
    final about = (await _way.invokeMapMethod<String, String>('about'))!, folder = about['folder']!;
    return Phone._(await Files.open(Directory(folder), const _Safe()), folder, about['says']!, about['development'] == 'yes');
  }
  /// The node this app carries for the application at an address, if it has a `library` for that (`linked`, of the package `appd_node`).
  Future<Node?> node(NodeLibrary library, String at) => Node.start(library, at, device: device, folder: '$folder/edge', says: says, development: development);
  /// Asks for the phone's owner. The reason is what the phone tells them it asks for. For [AppdApp.owner].
  static Future<Owned> owner(String reason) async => Owned.values.asNameMap()[await _way.invokeMethod<String>('owner', reason)] ?? Owned.none;
}
final class _Safe implements Safe {
  const _Safe();
  /// (Neither holds up what is drawn: they are answered beside it.)
  static const _way = MethodChannel('appd/safe');
  @override Future<String> read() async => await _way.invokeMethod<String>('read') ?? '';
  @override Future<void> write(String all) => _way.invokeMethod('write', all);
}
