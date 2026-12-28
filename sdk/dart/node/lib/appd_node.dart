/// What an app names to go on with no connection: `AppdScreens(at: …, node: linked)`, or `phone.node(linked, at)`.
library;

import 'package:flutter/services.dart';

const _way = MethodChannel('appd/node');

/// Starts a node in appd's edge host, which this app carries (`../../framework/edge`), and says which loopback port it listens on. By way of Swift
/// and Java: on Android the system checks a certificate for whoever hands over the app's context, and only Java has that.
Future<int> linked(String config) async => await _way.invokeMethod<int>('start', config) ?? -1;
