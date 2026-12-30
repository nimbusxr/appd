import 'dart:async';
import 'dart:math';

import 'package:appd/appd.dart';
import 'package:appd_blocks/appd_blocks.dart' as blocks;
import 'package:appd_phone/appd_phone.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter/gestures.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

import 'agree.dart';
import 'code.dart';
import 'words.dart';

/// A whole app for one application. It looks light or dark as the device is set, in the colours the application says.
///
/// A link opens the screen it names, whether the app is open or not ([FromLink] says what one may say). The app claims a scheme for that, or a
/// domain, where every app does: in `Info.plist` and in `AndroidManifest.xml`.
///
/// Android ends an app that is out of sight when it needs the room, and people do not know that: whoever comes back is where they were, and the
/// link that the app was opened with that time is not opened once more.
///
/// [at]: where the application's shell is, as a browser would open it. [pieces]: what draws a `piece` that a component places, by its name.
/// [owner]: how the device asks for its owner, where a button wants them. [agree]: how a person is asked whether they agree to a sentence, before
/// their device signs something for them; left out, it is a question of the app's with the two answers that are in [words]. [visits]: how a person gets to an address outside and
/// back, where a button leads to one; left out, in the system's own window over the app. [words]: what is said where the application says nothing of its own.
/// [node]: for an app that goes on with no connection, `linked` of the package `appd_node`.
class AppdScreens extends StatelessWidget {
  const AppdScreens({super.key, required this.at, this.pieces = const {}, this.owner = Phone.owner, this.agree, this.visits, this.words = const Words(), this.node});
  final String at; final Map<String, blocks.PieceBuilder> pieces; final Future<Owned> Function(String reason) owner; final Future<bool> Function(String sentence)? agree; final Visits? visits; final Words words; final NodeLibrary? node;
  @override Widget build(BuildContext context) => RootRestorationScope(restorationId: 'appd', child: _Screens(this));
}
/// Where somebody was, in the application at which address. The phone keeps it for as long as the app is among those that were open; null: it was not.
class _Was extends RestorableValue<(String at, List<Place> places)?> {
  @override (String, List<Place>)? createDefaultValue() => null;
  @override void didUpdateValue(Object? oldValue) => notifyListeners();
  @override (String, List<Place>)? fromPrimitives(Object? data) => switch (data) { [final String at, ...final places] => (at, [for (final one in places) Place('$one')]), _ => null };
  @override Object? toPrimitives() => value == null ? null : [value!.$1, for (final one in value!.$2) one.address];
}
class _Screens extends StatefulWidget {
  const _Screens(this.it);
  final AppdScreens it;
  @override State<_Screens> createState() => _ScreensState();
}
class _ScreensState extends State<_Screens> with WidgetsBindingObserver, RestorationMixin {
  final _page = GlobalKey<_PageState>(), _was = _Was();
  @override String get restorationId => 'screens';
  @override void restoreState(RestorationBucket? oldBucket, bool initialRestore) => registerForRestoration(_was, 'was');
  @override void initState() { super.initState(); WidgetsBinding.instance.addObserver(this); }
  @override void dispose() { WidgetsBinding.instance.removeObserver(this); _was.dispose(); super.dispose(); }
  /// A link that comes while the app is open; on an iPhone also the one it was opened with. (Whoever is told first has it: not `MaterialApp`, which
  /// would look for a page of its own by that name.)
  @override Future<bool> didPushRouteInformation(RouteInformation routeInformation) async { final link = routeInformation.uri; if (!link.hasScheme) return false; _page.currentState?._follows(link); return true; }
  @override Widget build(BuildContext context) => MaterialApp(debugShowCheckedModeBanner: false, home: _Page(widget.it, _was, key: _page));
}

class _Page extends StatefulWidget {
  const _Page(this.it, this.was, {super.key});
  final AppdScreens it; final _Was was;
  @override State<_Page> createState() => _PageState();
}
class _PageState extends State<_Page> with WidgetsBindingObserver {
  AppdApp? _app; String _at = '';
  /// How somebody got where they are; none is where the application was opened.
  List<Place> _places = const [];
  final _scrolls = <Place, _Scroll>{};
  Screen? _screen; void Function() _stop = () {}, _left = () {};
  /// The last screen that there was something of: it is drawn until the next one is there.
  ScreenView? _last; int _who = 0;
  Notice? _notice; Timer? _gone;
  double _came = 0;
  List<Place> get _all => _places.isEmpty ? [_app!.start] : _places;
  Place get _here => _all.last;
  bool get _deep => _places.length > 1;

  @override void initState() { super.initState(); WidgetsBinding.instance.addObserver(this); _then(_begins); }
  /// One after the other: a link may come while the application of the one before is not there yet.
  Future<void> _done = Future.value();
  void _then(Future<void> Function() does) => _done = _done.then((_) => mounted ? does() : null);
  late final Phone _phone;
  Future<void> _begins() async {
    _phone = await Phone.open(); if (!mounted) return;
    if (widget.was.value case (final at, final places)?) return _begin(at, null, places);
    // (Android says at the start which link it was, an iPhone tells it afterwards.)
    final link = Uri.tryParse(WidgetsBinding.instance.platformDispatcher.defaultRouteName), said = link == null || !link.hasScheme ? null : FromLink(link, development: _phone.development);
    if (said != null && said.opens && said.leads) return _begin('${said.at}', said);
    await _begin(widget.it.at); if (said != null && mounted) _goes(said);
  }
  void _follows(Uri link) => _then(() async { final said = FromLink(link, development: _phone.development); said.opens && said.leads ? await _begin('${said.at}', said) : _goes(said); });
  void _goes(FromLink link) { if (_app!.follow(link) case final to?) _opens(to); }
  /// The application at an address, from here on, in the place of the one before.
  Future<void> _begin(String at, [FromLink? link, List<Place> places = const []]) async {
    await link?.keep(_phone.device);
    final library = widget.it.node, node = library == null ? null : await _phone.node(library, at); if (!mounted) return;
    final before = _app, app = _app = AppdApp(at, device: _phone.device, node: node)..onGo = _opens..owner = widget.it.owner..agree = _asks..visits = widget.it.visits ?? _phone.visits();
    _left(); before?.close(); _left = app.listen(_told);
    _gone?.cancel(); _notice = null; _who = 0; _last = null; _at = at; _places = places; _scrolls.clear();
    if (link?.session case final session?) unawaited(app.signed(session));
    _shows();
  }
  Future<bool> _asks(String sentence) async { final it = widget.it; return it.agree?.call(sentence) ?? asksWhether(context, sentence, yes: it.words.agrees, no: it.words.notNow, accent: _theme.color('accent', MediaQuery.platformBrightnessOf(context) == Brightness.dark)); }
  blocks.Theme get _theme { final shell = _app!.view.shell; return blocks.Theme(shell['theme'], shell['accent'].text.isEmpty ? _ink : shell['accent'].text); }
  late final Map<String, blocks.PieceBuilder> _pieces = {'code': (_, piece) => QRCode(piece), ...widget.it.pieces};
  @override void dispose() { WidgetsBinding.instance.removeObserver(this); _gone?.cancel(); _stop(); _left(); _app?.close(); super.dispose(); }
  @override void didChangeAppLifecycleState(AppLifecycleState state) { final app = _app; if (app == null) return; app.device.seen = state == AppLifecycleState.resumed; if (app.device.seen) unawaited(_screen?.refresh()); }

  void _told() {
    final view = _app!.view;
    if (view.who != _who) { _who = view.who; _last = null; }
    if (view.notice != _notice) {
      _notice = view.notice; _gone?.cancel();
      // (That it takes a moment longer is so until it is answered.)
      if (_notice != null && _notice!.what != Told.waiting) { _gone = Timer(Duration(seconds: const {Told.done, Told.kept, Told.read}.contains(_notice!.what) ? 4 : 6), () => setState(() => _notice = null)); }
    }
    if (mounted) setState(() {});
  }
  void _shows() {
    widget.was.value = (_at, _places);
    final next = _app!.screen(_here), stop = _stop;
    _screen = next; _stop = next.listen(() { if (mounted) setState(() {}); }); stop();
    setState(() {});
  }
  void _opens(Place place) {
    // One of the ways in starts over from there; anything else is a step further, which the way back undoes.
    if (_app!.screen(place) == _screen) { unawaited(_screen!.refresh()); return; }
    _places = place == _app!.home || _app!.view.ways.any((it) => it.to == place) ? [place] : [..._all, place];
    FocusManager.instance.primaryFocus?.unfocus(); _shows();
  }
  void _back() { if (!_deep) return; final from = _here; _places = _places.sublist(0, _places.length - 1); if (!_places.contains(from)) _scrolls.remove(from); FocusManager.instance.primaryFocus?.unfocus(); _shows(); }

  @override Widget build(BuildContext context) {
    final app = _app; if (app == null) return const ColoredBox(color: Color(0x00000000));
    final dark = MediaQuery.platformBrightnessOf(context) == Brightness.dark, shell = app.view.shell, theme = _theme, words = widget.it.words;
    Color color(String word) => theme.color(word, dark)!;
    final next = _screen!.view, view = next.state == ScreenState.opening ? _last ?? next : _last = next, keeps = MediaQuery.viewPaddingOf(context), keys = MediaQuery.viewInsetsOf(context).bottom, soft = TextStyle(color: color('soft'), fontSize: 16);
    // What is below the page: the keyboard, or what the device keeps there where no way in is above it.
    final line = words.link(app.view.link), under = max(keys, app.view.ways.isEmpty ? keeps.bottom : 0.0);
    final told = line == null ? null : _Line(line, icon: app.view.link.down ? Icons.cloud_off : Icons.info_outline, dark: dark, bottom: under);
    final said = switch (view.state) { ScreenState.missing => words.missing, ScreenState.away when view.panels.isEmpty => words.away, _ => null };
    return AnnotatedRegion<SystemUiOverlayStyle>(
      value: dark ? SystemUiOverlayStyle.light : SystemUiOverlayStyle.dark,
      child: PopScope(canPop: !_deep, onPopInvokedWithResult: (gone, _) { if (!gone) _back(); }, child: Material(color: color('paper'), child: Stack(children: [
        Column(children: [
          SizedBox(height: keeps.top),
          _Top(brand: shell['brand'].text, back: _deep ? _back : null, says: words.back, home: () => _opens(app.home), ink: color('ink'), accent: color('accent'), on: color('onAccent')),
          Divider(height: 1, thickness: 1, color: color('line')),
          Expanded(child: Stack(fit: StackFit.expand, children: [RefreshIndicator(
            onRefresh: _screen!.refresh,
            child: SingleChildScrollView(
              key: ObjectKey(view.panels.isEmpty ? _screen : _screenOf(view)), controller: _scrolls.putIfAbsent(_here, _Scroll.new), physics: const AlwaysScrollableScrollPhysics(), padding: EdgeInsets.only(bottom: line == null ? under : 0),
              child: Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: [
                said != null ? Padding(padding: const EdgeInsets.all(40), child: Center(child: Text(said, style: soft))) : blocks.BlockPanels(view, app, pieces: _pieces, theme: theme),
                // (It goes on under what is said of the connection, and can be scrolled as much further.)
                if (told != null) Visibility.maintain(visible: false, child: told),
              ]),
            ),
          ), if (told != null) Positioned(left: 0, right: 0, bottom: 0, child: _JustCame(told))])),
          if (app.view.ways.isNotEmpty && keys == 0) _Ways(app.view.ways, here: _here, open: _opens, ink: color('ink'), soft: color('soft'), line: color('line'), bottom: keeps.bottom),
        ]),
        // On an iPhone a finger from the side of the screen goes back. (Android says so by itself.)
        if (_deep && defaultTargetPlatform == TargetPlatform.iOS) PositionedDirectional(start: 0, top: 0, bottom: 0, width: 24, child: GestureDetector(
          behavior: HitTestBehavior.translucent, excludeFromSemantics: true, dragStartBehavior: DragStartBehavior.down, onHorizontalDragStart: (_) => _came = 0,
          onHorizontalDragUpdate: (it) => _came += it.delta.dx, onHorizontalDragEnd: (_) { if ((Directionality.of(context) == TextDirection.rtl ? -_came : _came) > 60) _back(); },
        )),
        if (_notice case final it?) Positioned(left: 16, right: 16, bottom: max(keys, keeps.bottom) + (line == null ? 16 : 50), child: IgnorePointer(child: Center(child: Semantics(liveRegion: true, child: DecoratedBox(
          decoration: BoxDecoration(color: color('ink'), borderRadius: BorderRadius.circular(14)),
          child: Padding(padding: const EdgeInsets.symmetric(horizontal: 18, vertical: 13), child: Text(it.said ?? words.of(it.what), style: TextStyle(color: color('paper'), fontSize: 15, fontWeight: FontWeight.w600))),
        ))))),
      ]))),
    );
  }
  /// As with the other frames (`../compose`, `../swiftui`): an application that names no accent has its buttons in the colour of its letters.
  static const _ink = 'light-dark(#111111, #f4f3f0)';
  Object _screenOf(ScreenView view) => identical(view, _last) && _screen!.view.state == ScreenState.opening ? _shown : _shown = _screen!;
  late Object _shown = _screen!;
}

/// How far somebody scrolled on a page, also while another is there: whoever comes back is where they were.
class _Scroll extends ScrollController {
  double _at = 0;
  @override ScrollPosition createScrollPosition(ScrollPhysics physics, ScrollContext context, ScrollPosition? oldPosition) =>
    ScrollPositionWithSingleContext(physics: physics, context: context, initialPixels: _at, keepScrollOffset: false, oldPosition: oldPosition);
  @override void detach(ScrollPosition position) { if (position.hasPixels) _at = position.pixels; super.detach(position); }
}

class _Top extends StatelessWidget {
  const _Top({required this.brand, required this.back, required this.says, required this.home, required this.ink, required this.accent, required this.on});
  final String brand, says; final VoidCallback? back; final VoidCallback home; final Color ink, accent, on;
  @override Widget build(BuildContext context) => SizedBox(height: 54, child: Padding(padding: const EdgeInsets.symmetric(horizontal: 16), child: Row(spacing: 9, children: [
    if (back != null) Semantics(button: true, label: says, child: GestureDetector(onTap: back, behavior: HitTestBehavior.opaque, child: SizedBox.square(dimension: 40, child: Icon(Icons.arrow_back_ios_new, size: 20, color: ink)))),
    // (It is not known before the application answered for the first time.)
    if (brand.isNotEmpty) Semantics(button: true, label: brand, excludeSemantics: true, child: GestureDetector(onTap: home, behavior: HitTestBehavior.opaque, child: Row(spacing: 9, children: [
      Container(width: 28, height: 28, alignment: Alignment.center, decoration: BoxDecoration(color: accent, borderRadius: BorderRadius.circular(8)), child: Text(brand.characters.first, style: TextStyle(color: on, fontSize: 16, fontWeight: FontWeight.w700))),
      Text(brand, style: TextStyle(color: ink, fontSize: 22, fontWeight: FontWeight.w700, letterSpacing: -0.7)),
    ]))),
  ])));
}

/// What the device says about itself when it cannot reach the origin, or when something done meanwhile was not applied afterwards.
/// It is at the foot of the page, and nothing moves for it: what somebody is about to press stays where it is, and is still pressed where this has just
/// come over it.
class _Line extends StatelessWidget {
  const _Line(this.said, {required this.icon, required this.dark, required this.bottom});
  final String said; final IconData icon; final bool dark; final double bottom;
  @override Widget build(BuildContext context) {
    final ink = dark ? const Color(0xfff7c078) : const Color(0xff8a4b08);
    return ColoredBox(color: dark ? const Color(0xff38260d) : const Color(0xfffff4e5), child: Padding(padding: EdgeInsets.fromLTRB(16, 8, 16, 8 + bottom), child: Row(spacing: 8, children: [
      Icon(icon, size: 16, color: ink), Expanded(child: Semantics(liveRegion: true, child: Text(said, style: TextStyle(color: ink, fontSize: 13, height: 18 / 13, fontWeight: FontWeight.w500)))),
    ])));
  }
}

/// What has come over the page by itself lets a finger through at first: one that was on its way already is for what was there before.
/// Half a second is longer than a finger takes from where somebody looks to where they press.
class _JustCame extends StatefulWidget {
  const _JustCame(this.child);
  final Widget child;
  @override State<_JustCame> createState() => _JustCameState();
}
class _JustCameState extends State<_JustCame> {
  bool _settled = false;
  late final _soon = Timer(const Duration(milliseconds: 500), () => setState(() => _settled = true));
  @override void initState() { super.initState(); _soon; }
  @override void dispose() { _soon.cancel(); super.dispose(); }
  @override Widget build(BuildContext context) => IgnorePointer(ignoring: !_settled, child: widget.child);
}

class _Ways extends StatelessWidget {
  const _Ways(this.ways, {required this.here, required this.open, required this.ink, required this.soft, required this.line, required this.bottom});
  final List<Way> ways; final Place here; final void Function(Place) open; final Color ink, soft, line; final double bottom;
  @override Widget build(BuildContext context) => Container(
    decoration: BoxDecoration(border: Border(top: BorderSide(color: line))), padding: EdgeInsets.only(bottom: bottom),
    child: Row(children: [for (final way in ways) Expanded(child: Semantics(button: true, selected: way.holds(here), child: InkWell(onTap: () => open(way.to), child: SizedBox(height: 48, child: Center(child: Text(way.badge.isEmpty ? way.label : '${way.label} ${way.badge}', style: TextStyle(color: way.holds(here) ? ink : soft, fontSize: 13, fontWeight: way.holds(here) ? FontWeight.w600 : FontWeight.w500)))))))]),
  );
}
