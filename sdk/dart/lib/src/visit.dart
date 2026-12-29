// A press that takes somebody to an address outside, where they do something that only they can do there: pay, put their name under a
// paper, let something else of theirs be used, say who they are. What they come back with goes into the press.
//
//   { "method": "POST", "path": "/fees", "body": { "loan": "l-7", "came": { "$value": "came" } }, "visit": { "to": "{address}", "came": "came" } }
//
// Where the address is known they leave at once, and the press is sent once they are back. Where only an answer has it (`{address}`) the press
// is sent first, and once more when they are back. A phone may end the app meanwhile: so what was pressed is written down until then.
import 'json.dart';

/// How this app takes somebody to an address outside and back, for a button that leads to one. The app hands it over ([AppdApp.visits]).
final class Visits {
  const Visits(this.back, this.open, {this.came});
  /// Where they come back to: an address of the app's own, "library:/back". Whoever sends people back wants to know it beforehand, letter for letter.
  final String back;
  /// Says to which address they came back, or null where they closed it.
  final Future<String?> Function(Uri to) open;
  /// To which address somebody came back whose app had been ended meanwhile, said once.
  final Future<String?> Function()? came;
}

/// What a component says of such a press.
final class Visit {
  const Visit._(this.to, this.came);
  final String to, came;
  static Visit? of(Json said) => said.isNull ? null : Visit._(said['to'].text, said['came'].text);

  /// What [leads] says of an address that is none a device opens.
  static const no = 'no';
  static final _names = RegExp(r'\{([\w.]+)\}'), _address = RegExp(r'^(https?)://([^/?#]+)', caseSensitive: false), _plain = RegExp(r'^[\x21-\x7e]+$');
  static const _known = 'back';

  /// Has only the answer the address?
  bool get asksFirst => _names.allMatches(to).any((it) => it[1] != _known);
  /// Where it leads; null where the answer has no such address, so that there is nowhere to go. (The cases: sdk/schemas/visits.json.)
  String? leads(String back, [Json answer = const Json(null)]) {
    var none = false;
    final it = to.replaceAllMapped(_names, (name) {
      final said = name[1] == _known ? back : answer.at(name[1]!).text; if (said.isEmpty) none = true;
      return name[1] != _known && name[0] == to ? said : _encoded(said);
    });
    return none ? null : _opens(it) ? it : no;
  }
  static String _encoded(String said) => Uri.encodeComponent(said).replaceAllMapped(RegExp(r"[!'()*]"), (one) => '%${one[0]!.codeUnitAt(0).toRadixString(16).toUpperCase()}');
  /// A page, encrypted on its way unless it is this machine's own, and none that looks like another's.
  static bool _opens(String to) {
    final it = _address.firstMatch(to), at = it?[2] ?? '';
    if (it == null || !_plain.hasMatch(to) || to.contains(r'\') || at.contains('@')) return false;
    final name = at.replaceFirst(RegExp(r':\d*$'), '').toLowerCase();
    return it[1]!.toLowerCase() == 'https' || const {'localhost', '127.0.0.1', '[::1]'}.contains(name) || name.endsWith('.localhost');
  }
  /// What somebody came back with, or null where that is no coming back.
  static Map<String, Object?>? brought(String address, String back) {
    final all = address.split('#').first, i = all.indexOf('?'), said = <String, String>{};
    for (final one in (i < 0 ? '' : all.substring(i + 1)).split('&')) {
      final at = one.indexOf('='), name = _said(at < 0 ? one : one.substring(0, at));
      if (name.isNotEmpty) said.putIfAbsent(name, () => at < 0 ? '' : _said(one.substring(at + 1)));
    }
    return (i < 0 ? all : all.substring(0, i)) == back && said.isNotEmpty ? {'at': back, 'said': said} : null;
  }
  static String _said(String part) { try { return Uri.decodeQueryComponent(part); } catch (_) { return part; } }
}
