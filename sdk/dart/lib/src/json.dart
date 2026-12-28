import 'dart:convert';

import 'place.dart';

/// What a component said, as the JSON it is, with no types of any business in here. What is not there is null, empty or no, and never an
/// error: a piece that says less than another is still drawn. It is the value that `jsonDecode` made, and costs nothing beside it.
extension type const Json(Object? value) {
  /// What a text says; null if it is no JSON.
  factory Json.of(String text) {
    try { return Json(jsonDecode(text)); } on FormatException { return const Json(null); }
  }

  /// The value of one property.
  Json operator [](String name) { final it = value; return Json(it is Map ? it[name] : null); }
  /// Whether an object has the property at all: `"session": null` says something that no `session` does not.
  bool has(String name) { final it = value; return it is Map && it.containsKey(name); }
  bool get isNull => value == null;
  bool get isTrue => value == true;
  bool get isObject => value is Map;
  List<Json> get list { final it = value; return it is List ? it.cast<Json>() : const []; }
  Iterable<(String, Json)> get entries { final it = value; return it is Map ? it.entries.map((one) => (one.key as String, Json(one.value))) : const []; }
  double? get number { final it = value; return it is num ? it.toDouble() : null; }
  int? get whole => number?.round();
  /// It as a text, where it is one.
  String? get word { final it = value; return it is String ? it : null; }
  /// The value as a person reads it: a list and an object say nothing.
  String get text => switch (value) {
    String it => it,
    double it when it == it.truncateToDouble() && it.abs() < 1e15 => '${it.toInt()}',
    num() || bool() => '$value',
    _ => '',
  };
  /// Where a piece leads: `piece['to'].place`. Null if it leads nowhere.
  Place? get place => text.isEmpty ? null : Place(text);
  /// What is at a path in it: "of.title".
  Json at(String path) => path.split('.').fold(this, (it, name) => it[name]);
  /// The names of the inputs whose values go somewhere in here.
  Set<String> get asks => switch (value) {
    {r'$value': String name} => {name},
    Map it => {for (final one in it.values) ...Json(one).asks},
    List it => {for (final one in it) ...Json(one).asks},
    _ => const {},
  };
}

/// Whether two values of JSON say the same. 2 and 2.0 do.
bool same(Object? a, Object? b) {
  if (identical(a, b)) return true;
  if (a is Map) return b is Map && a.length == b.length && a.entries.every((one) => b.containsKey(one.key) && same(one.value, b[one.key]));
  if (a is List) { if (b is! List || a.length != b.length) return false; for (var i = 0; i < a.length; i++) { if (!same(a[i], b[i])) return false; } return true; }
  return a == b;
}

/// `next`, in which whatever is as it `was` is the same object as before: whoever draws can tell by looking. In a list, what has a `key`
/// is compared with the one of that key, wherever that stood.
Object? kept(Object? next, Object? was) {
  if (identical(next, was)) return was;
  if (next is Map && was is Map) {
    var whole = next.length == was.length; final made = <String, Object?>{};
    for (final MapEntry(key: name as String, :value) in next.entries) {
      final had = was[name], one = kept(value, had);
      if (!identical(one, had) || (had == null && !was.containsKey(name))) whole = false;
      made[name] = one;
    }
    return whole ? was : made;
  }
  if (next is List && was is List) {
    var whole = next.length == was.length; final made = <Object?>[];
    final by = {for (final one in was) if (one is Map && one['key'] is String) one['key']: one};
    for (var i = 0; i < next.length; i++) {
      final it = next[i], key = it is Map ? it['key'] : null, had = i < was.length ? was[i] : null, one = kept(it, key is String ? by[key] : had);
      if (!identical(one, had)) whole = false;
      made.add(one);
    }
    return whole ? was : made;
  }
  return next == was ? was : next;
}
