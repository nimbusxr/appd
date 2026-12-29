/// The phone an app runs on, for [AppdApp]: its files, its safe place for secrets and its owner.
///
///     final phone = await Phone.open(), app = AppdApp(at, device: phone.device)..owner = Phone.owner;
library;

import 'dart:io';

import 'package:appd/appd.dart';
import 'package:flutter/services.dart';

final class Phone {
  const Phone._(this.device, this.folder, this.says, this.development, this.id);
  /// Whoever is signed in, and the key of a node, are in the Keychain, or sealed with a key that is in the Keystore. The rest is in [folder].
  final Device device;
  /// Where the app may keep what is its own, and what the phone calls this app, "Library for iOS 1.0": both for [Node.start].
  final String folder, says;
  /// The app is being developed: it runs in a simulator, or was built to be debugged. A link may say more to it ([FromLink]).
  final bool development;
  /// What the phone knows this app by: "example.library".
  final String id;

  static const _way = MethodChannel('appd/phone');
  static Future<Phone> open() async {
    final about = (await _way.invokeMapMethod<String, String>('about'))!, folder = about['folder']!;
    return Phone._(await Files.open(Directory(folder), const _Safe()), folder, about['says']!, about['development'] == 'yes', about['id']!);
  }
  /// The node this app carries for the application at an address, if it has a `library` for that (`linked`, of the package `appd_node`).
  Future<Node?> node(NodeLibrary library, String at) => Node.start(library, at, device: device, folder: '$folder/edge', says: says, development: development);
  /// Takes the person to an address outside and back, for [AppdApp.visits]: in the system's own window on an iPhone, and in a tab of the browser over the
  /// app on Android. People are signed in there as they are in their browser, and the app sees nothing of what they do. They come back to `back`: left out,
  /// "<the app's id>:/back", for which there is nothing to set up. (Another one an Android app says in its manifest: with an `intent-filter` for
  /// `us.nimbusxr.appd.visit.VisitActivity`. So does one whose id has a capital or an underscore in it, since no address begins like that.)
  Visits visits([String? back]) {
    final at = back ?? '$id:/back';
    return Visits(at, (to) => _way.invokeMethod<String>('visit', {'to': '$to', 'back': at}), came: () => _way.invokeMethod<String>('came'));
  }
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
