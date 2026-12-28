import 'dart:convert';

import 'json.dart';

/// Where a screen is. An app opens it (`app.screen(place)`), compares it, and keeps it. What it says is for the application's components,
/// which own their addresses and change them when they like. One comes from a piece (`piece['to'].place`), from the top of the application
/// (`app.home`), from a way in, or from a link.
final class Place {
  const Place._(this.address);
  /// From what a component wrote, or an app kept: "shelf/a b" and "shelf/a%20b" are one place.
  factory Place(String address) => Place.of(address.split('/').where((one) => one.isNotEmpty).map(read));
  /// From what each of its parts says.
  factory Place.of(Iterable<String> parts) => Place._(parts.where((one) => one.isNotEmpty).map(written).join('/'));

  /// As it stands in an address, and as an app keeps it: "book/42". The one where the application begins is "".
  final String address;
  Iterable<String> get parts => address.split('/').where((one) => one.isNotEmpty).map(read);

  /// With what it leaves open filled in: "book/{id}" is "book/42" then. What is filled in is one part of it, whatever that says.
  Place filled(Json values) => Place.of(parts.map((one) => told(one, values)));
  /// Whether this is that place, or one below it: "loans/7" is below "loans".
  bool within(Place other) => this == other || (other.address.isNotEmpty && address.startsWith('${other.address}/'));

  @override bool operator ==(Object other) => other is Place && other.address == address;
  @override int get hashCode => address.hashCode;
  @override String toString() => 'Place';

  /// A name as one part of an address, whatever is in it: as the shell writes it too.
  static String written(String name) => Uri.encodeComponent(name).replaceAllMapped(RegExp('%(?:2[46BC]|3[ABD]|40)'), (it) => Uri.decodeComponent(it[0]!));
  /// What a part of an address says. One that is not written as in an address is what it is: "50% off".
  static String read(String part) { try { return Uri.decodeComponent(part); } catch (_) { return part; } }
}

/// The application's wording, with what an answer said in it: "{book} is lent".
String told(String words, Json answer) => words.replaceAllMapped(RegExp(r'\{([\w.]+)\}'), (it) => answer.at(it[1]!).text);

/// As it is sent: what is no JSON of its own (a date, say) says it with `toJson`, or is written as a text.
String sent(Object? body) => jsonEncode(body, toEncodable: (it) => it is DateTime ? it.toUtc().toIso8601String() : it is Place ? it.address : (it as dynamic).toJson());
