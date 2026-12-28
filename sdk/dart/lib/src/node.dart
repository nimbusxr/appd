import 'dart:convert';
import 'dart:math';

import 'device.dart';

/// What starts a node inside this app: it is given what a node has to know, as JSON, and answers with the port it listens on, or with -1. Only
/// an app that carries components has one (`linked`, of the package `appd_node`). Any other asks its host each time, and writes nothing about it.
typedef NodeLibrary = Future<int> Function(String config);

/// The node this app carries for an application: the components its composition embeds on a device, a copy of what this device reads, and what
/// was done here while out of reach. The app talks to it exactly as it would talk to the origin; while the origin can be reached it only
/// passes things on.
final class Node {
  const Node._(this.origin, this.name, this.word);
  /// Where it listens, "http://127.0.0.1:49152", and what it is called there: `/@name` before an address of the application.
  final String origin, name;
  /// Every app on a phone reaches the address the node listens at. It answers this one only, which says this with each request.
  final String word;

  /// Made anew each time the app starts, kept nowhere and told to nobody. One for all of them, as the listener is.
  static final String _word = _random();
  static String _random() { final any = Random.secure(); return base64Encode([for (var i = 0; i < 32; i++) any.nextInt(256)]); }

  /// Starts the node for the application at an address, or finds the one already started. null when it cannot be: the app then talks to the origin
  /// itself. [folder]: one of the app's own, which no backup carries to another device. [says]: what this node calls itself when it asks the origin
  /// for what it should hold, "Library for iOS 1.0".
  /// [development]: the app is being developed, and a script may say on which port it listens. It answers whoever asks then.
  static Future<Node?> start(NodeLibrary library, String at, {required Device device, required String folder, String says = '', bool development = false}) async {
    final to = Uri.parse(at), app = to.pathSegments.where((one) => one.isNotEmpty).firstOrNull;
    // (A node that is there already, "/@desk-1/library/…", is talked to as it is.)
    if (app == null || app.startsWith('@')) return null;
    // What a link said that set this device up ([FromLink.keep]): with `scopes` it is one of the operator's, once they have enrolled its key.
    final [scopes, peers, named, edge] = [for (final one in told) device.recall('$one:${home(to)}')];
    final port = development ? int.tryParse(edge) : null;
    // Named for the application and where it is from: "library-example-com-443".
    final name = (named.isEmpty ? '$app-${to.authority}${scopes.isEmpty ? '' : '-enrolled'}' : named).replaceAll(RegExp('[^A-Za-z0-9-]'), '-');
    // The secret half of its key, which is what the origin knows this device by. There is no second place for it, so there is no node without.
    final key = await device.secret('node:$name', _random); if (key == null) return null;
    int heard; try { heard = await library(jsonEncode({'node': name, 'origin': to.origin, 'app': app, 'data': folder, 'key': key, 'word': _word, if (says.isNotEmpty) 'says': says,
      if (scopes.isNotEmpty) 'scopes': scopes, if (peers.isNotEmpty) 'peers': peers, if (port != null) ...{'port': port, 'anyone': true}})); } catch (_) { return null; }
    return heard > 0 ? Node._('http://127.0.0.1:$heard', name, _word) : null;
  }
  /// What a link may say of it.
  static const told = ['scopes', 'peers', 'node', 'edge'];
  /// The application at an address, and its scope: what is remembered of a device is for that one.
  static String home(Uri at) => '${at.origin} ${at.pathSegments.where((one) => one.isNotEmpty).take(2).join('/')}';
}
