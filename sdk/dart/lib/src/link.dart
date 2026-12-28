import 'device.dart';
import 'node.dart';

/// What a link says that an app was opened with. It goes to a screen of what the app shows already, by its whole address:
/// `appd-screen://open?at=https://host/library/main/desk/book/42`. It may come from anybody, in a message, on a page or from another app, so nothing else
/// in it counts: not which server is asked, nor as whom. What the app opens first is for the app to say. ([AppdApp.follow])
///
/// Where a domain says that its pages are this app's, a link of the web comes in as well, and is that address itself.
///
/// In an app that is being developed (in a simulator, or built to be debugged) a link opens any shell, which is how a script starts from where it needs to,
/// unless it says `&as=released`: then it is taken as anywhere else. It may say whose session it is (`&session=…`), and which port the app's node
/// listens on (`&edge=…`), for a script that cuts it off. A device of the operator's names the scopes it works for (`&scopes=north,main`), and is one once
/// they have enrolled it; the name they gave it where there are several (`&node=…`), and the other devices it can reach with no network in between
/// (`&peers=http://…/_mesh/{node},…`).
final class FromLink {
  factory FromLink(Uri link, {required bool development}) {
    final web = _isWeb(link); Map<String, String> said; try { said = web ? const {} : link.queryParameters; } on FormatException { said = const {}; }
    final at = web ? link : Uri.tryParse(said['at'] ?? '') ?? Uri(), opens = !web && development && said['as'] != 'released';
    return FromLink._(at, opens, opens ? said : const {});
  }
  const FromLink._(this.at, this.opens, this._said);
  final Uri at; final Map<String, String> _said;
  /// It is for whatever is at that address, and not only for a screen of what the app shows already.
  final bool opens;
  /// Whose session it is, where it says so. "": nobody's.
  String? get session => _said['session'];
  /// Whether an application can be there: at the address of a shell, or of a screen below it.
  bool get leads { final all = [...at.pathSegments.where((one) => one.isNotEmpty)]; return _isWeb(at) && at.host.isNotEmpty && all.length - (all.isNotEmpty && all[0].startsWith('@') ? 1 : 0) >= 3; }
  /// What this device is to its operator it remembers from the link that set it up: [Node.start] goes by it from here on.
  Future<void> keep(Device device) async { for (final MapEntry(:key, :value) in _said.entries) { if (Node.told.contains(key)) await device.keep('$key:${Node.home(at)}', value); } }
}
bool _isWeb(Uri it) => it.isScheme('http') || it.isScheme('https');
