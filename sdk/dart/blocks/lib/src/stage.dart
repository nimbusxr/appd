import 'package:appd/appd.dart' show AppdApp, Json, Panel, Done, Kept, Refused, Unreachable, same;
import 'package:flutter/scheduler.dart';
import 'package:flutter/widgets.dart';

import 'block.dart';
import 'follow.dart';
import 'piece.dart';
import 'style.dart';

/// Tells whoever hears it that something is another way.
class Note extends ChangeNotifier { void tell() => notifyListeners(); }

/// What all the blocks of a panel have together: what was typed, chosen and put, and what a press leads to.
class Stage {
  final entries = Entries();
  late final motion = Motion(this);
  Theme theme = Theme();
  AppdApp? app;
  String media = '';
  Map<String, PieceBuilder> pieces = const {};
  /// The pieces that cannot be here, by name.
  final gone = <String>{};
  /// One of its buttons is doing differently, or a piece cannot be here.
  final note = Note();
  Panel? _panel;
  Panel? get panel => _panel;
  set panel(Panel? it) {
    if (identical(it, _panel)) return;
    _panel = it; entries.panel = it;
    leave(); _heeds = it?.heeds(_hears);
    entries.stand(it?.signed ?? const {}); note.tell();
  }
  void Function()? _heeds;
  /// Nobody draws it any more: it hears of nothing.
  void leave() { _heeds?.call(); _heeds = null; }
  /// Something else was put on the screen: under a name of this panel, or of another that something here goes by.
  void _hears(String at) { if (entries.isNews(at) case (final name, final now)?) { if (entries.isOthers(name) || !motion.goes(name, now)) entries.hears(name, now); } }
  bool _asked = false;
  /// Somebody is being asked something, by the app or by the device.
  bool get asked => _asked;
  set asked(bool it) { if (it != _asked) { _asked = it; note.tell(); } }
  void cannot(String name) { if (gone.add(name)) note.tell(); }
  /// Nobody types any more.
  void Function() focus = () {};
  /// The names of all that can be dragged, whether it is there now or not.
  final drags = <String>{};
  /// Whoever drew the panel has it on a screen.
  bool drawn = true;
  /// Its component is saying something: whoever is told of it now is being drawn already.
  bool taking = false;

  Object? _said;
  List<Block> _blocks = const [];
  final _inside = <Block>[];
  /// The requests that these blocks make, and the inputs of which one of them says why they were refused.
  final _requests = <Json>[];

  /// What its component says now. What is as it was stays the same object.
  List<Block> take(Json said) {
    if (identical(said.value, _said)) return _blocks;
    _said = said.value; taking = true;
    _blocks = Block.all(said.list, _blocks);
    _requests.clear(); drags.clear();
    _begins([..._blocks, ..._inside]);
    taking = false;
    return _blocks;
  }
  /// A block that a piece draws inside itself.
  Block takeInside(Json said, Block? was) {
    final now = Block.of(said, 'inside', was);
    if (!identical(now, was)) { _inside..remove(was)..add(now); _begins([now], more: true); }
    return now;
  }
  /// The values that a component begins with, and the requests it may make: of all blocks, also of those that nobody sees yet. An input that
  /// says no value has the one that is said for its name, beside it or around it. [more]: these come to what is there, and take back nothing that was said.
  void _begins(List<Block> blocks, {bool more = false}) {
    final first = <String, Object?>{};
    for (final one in blocks) { _begin(one.json, first); }
    for (final MapEntry(key: name, :value) in first.entries) { if (!more || value != null) entries.begin(name, value, panel); }
  }
  void _begin(Json block, Map<String, Object?> first) {
    void asks(Json press) { if (!press['path'].isNull) _requests.add(press); }
    for (final (name, value) in block['values'].entries) { first[name] = value.value; }
    for (final (word, said) in block.entries) {
      switch (word) {
        case 'press' || 'hold': asks(said);
        case 'on': for (final (_, one) in said.entries) { asks(one); }
        case 'drag': for (final one in Dragged.all(said)) { drags.add(one.name); for (final stop in one.stops) { asks(stop.press); } }
        case 'fallback': _begin(said, first);
        default:
          final kind = Kind.of(word);
          if (kind == null) continue;
          if (!kind.takes) { for (final one in said[kind.holds].list) { _begin(one, first); } continue; }
          final name = said['name'].text;
          if (!first.containsKey(name) || !said['value'].isNull) first[name] = said['value'].value;
      }
    }
  }

  /// Whether it is still there: its component says it, and its panel is on a screen.
  bool has(Block block) => drawn && [..._blocks, ..._inside].any((it) => it.has(block.mark));
  /// Does what a press says: a request, a place to go to, or only another value on the screen. Where it names a reason to ask for this device's
  /// owner, nothing of it is done without their yes. Whether it was done, or is kept.
  Future<bool> does(Json said) async {
    final app = this.app, panel = this.panel;
    // (A request asks for them itself.)
    if (!said['owner'].isNull && said['path'].isNull && app != null && !await app.owns(said['owner'].text)) return false;
    for (final (name, value) in said['put'].entries) { if (!motion.goes(name, value.value)) entries.put(name, value.value, panel); }
    if (said['to'].place case final to?) app?.onGo?.call(to);
    if (said['path'].isNull || panel == null) return true;
    // Whoever presses a button has finished typing: the keyboard is not left over what the button brings.
    focus();
    final action = panel.action(said), given = {for (final name in action.asks) name: ?entries.known(name)};
    switch (await action.press(given)) {
      // A question leaves what was typed for it.
      case Done() || Kept(): if (!action.looks) given.forEach((name, value) => entries.finish(name, value, panel)); return true;
      case Refused() || Unreachable(): return false;
    }
  }
  /// What a piece is told: what its component says, and directly in it the value of a name, and this device's word on what it did for somebody.
  Json told(Json says) => Json({for (final (key, one) in says.entries) key: switch (one.value) { {r'$value': String name} => entries.value(name), {r'$slip': String id} => panel?.handed(id).slip, final other => other }});
  /// There is no answer to it yet.
  bool isSending(Json said) => !said['path'].isNull && (panel?.action(said).sending ?? false);
  /// It puts what is there already: of several to choose from, this one is chosen.
  bool isChosen(Json said) => said['put'].entries.isNotEmpty && said['put'].entries.every((one) => same(entries.value(one.$1), one.$2.value));
  /// Why what is in this input was refused, until what asked for it is pressed again.
  String? refusal(String name) { for (final one in _requests) { final why = panel?.action(one).outcome?.fields[name]; if (why != null) return why; } return null; }
}

/// One value on the screen. [given]: what its component gave it to begin with. [typed]: and so done with once something was done with it.
///
/// [before]: what stood here before this device put something here itself. While that is so nobody else changes it, and no request takes it along.
///
/// [left]: another panel had put this here before a component said what it is to begin with.
class Entry extends Note { Object? value, given; bool typed = false, left = false; (Object?,)? before; }

/// What is typed, chosen and put on a panel, by name. Each is watched for itself: another value draws only the blocks that go by it.
///
/// A name is this panel's own. `loan/back` is `back` in the panel `loan`, on the same screen: the screen has it, and says when it is another.
class Entries {
  final _all = <String, Entry>{};
  Panel? _panel; String? _begins;
  /// This panel is putting something on the screen just now.
  bool _putting = false;
  /// The panel these are of. Without one, in a preview, every name is its own.
  set panel(Panel? it) { _panel = it; _begins = it == null ? null : '${it.id}/'; for (final MapEntry(:key, :value) in _all.entries) { if (isOthers(key)) _stands(value, it?.given(key)); } }
  /// A name as it is called here: `loan/back` is `back` in the panel `loan` itself.
  String _called(String name) => switch (_begins) { final begins? when name.startsWith(begins) => name.substring(begins.length), _ => name };
  bool isOthers(String name) => _begins != null && name.contains('/');
  /// What now stands under a name of the screen, if anything here goes by it and has something else. Not where this device put something itself: that
  /// is there as long as it [stand]s.
  (String, Object?)? isNews(String at) {
    final name = _called(at), own = name != at, had = _all[name];
    if ((had == null && !own) || (own && (_putting || had?.before != null))) return null;
    final now = _panel?.given(name); return same(now, had?.value) ? null : (name, now);
  }
  void hears(String name, Object? now) { final it = entry(name); it..left = it.left || it.given == null..typed = false; _stands(it, now); }
  void _stands(Entry it, Object? now) { if (!same(it.value, now)) { it.value = now; _tell([it]); } }
  /// (Whoever is told while a panel is being drawn is told after that: it may be on another one, which was drawn already.)
  void _tell(List<Entry> all) {
    void tell() { for (final it in all) { it.tell(); } }
    if (SchedulerBinding.instance.schedulerPhase == SchedulerPhase.persistentCallbacks) { SchedulerBinding.instance.addPostFrameCallback((_) => tell()); } else { tell(); }
  }
  /// Where somebody is typing.
  String? typing;
  Entry entry(String said) {
    final name = _called(said);
    return _all[name] ??= switch (isOthers(name) ? _panel?.given(name) : null) { final now? => Entry()..value = now..left = true, _ => Entry() };
  }
  Object? value(String name) => (_all[_called(name)] ?? (isOthers(name) ? entry(name) : null))?.value;
  double? number(String name) { final it = value(name); return it is num ? it.toDouble() : null; }
  /// What a request takes along of it: not what this device put there. (Of another panel's it asks the screen, which knows what that is.)
  Object? known(String name) { final it = _all[_called(name)]; return it == null || it.before != null || isOthers(_called(name)) ? null : it.value; }
  /// This stands there because the device put it there, and nothing else does: whatever else it had put there is as it was before.
  void stand(Map<String, String> texts) {
    final other = [
      for (final MapEntry(:key, value: it) in _all.entries) if (!texts.containsKey(key) && it.before != null) it..value = it.before!.$1..before = null,
      for (final MapEntry(:key, :value) in texts.entries) if (entry(key) case final it when it.before == null || it.value != value) it..before ??= (it.value,)..value = value,
    ];
    _tell(other);
  }
  /// It moves, and is on its way.
  void moves(String name, double at) { final it = entry(name); if (it.value != at) { it..value = at..tell(); } }
  /// What it was about is not there any more: it is what its component gave it.
  void forget(String name, Panel? panel) => put(name, _all[_called(name)]?.given, panel);
  /// It has that until somebody says something else. Another one later is taken over, but not where somebody is typing.
  void begin(String name, Object? value, Panel? panel) { final it = entry(name); if (same(value, it.given) || typing == name) return; it.given = value; if (it.left) { it.left = false; } else { put(name, value, panel); } }
  void put(String said, Object? value, Panel? panel, {bool typed = false}) {
    final name = _called(said), it = entry(name);
    if (it.before != null) { it.before = (value,); return; }
    // (What is another panel's stands here as soon as the screen says so: not at all where this device has put something there.)
    final own = !isOthers(name), other = own && !same(it.value, value);
    if (own) it..typed = typed..value = value;
    // For the other panels, which know it as "this panel/name".
    _putting = true; panel?.put(name, value); _putting = false;
    if (other) it.tell();
  }
  /// Something was done with it: a field is empty again, unless something else was typed there since.
  void finish(String name, Object? value, Panel? panel) { final it = _all[_called(name)]; if (it != null && it.typed && same(it.value, value)) put(name, null, panel); }
}
