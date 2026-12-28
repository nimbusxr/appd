import 'package:appd/appd.dart' show AppdApp, Json, Panel;
import 'package:flutter/scheduler.dart';
import 'package:flutter/widgets.dart';

import 'arrange.dart';
import 'block_view.dart';
import 'piece.dart';
import 'stage.dart';
import 'style.dart';

/// Draws the blocks of one piece of a panel. [pieces]: what the app draws its own way, by the name a component calls it. [theme]: the
/// application's colours, if they are not the shell's. A screen whose panels are all made of blocks is drawn by `BlockScreen`.
class Blocks extends StatelessWidget {
  const Blocks(this.blocks, {super.key, required this.panel, required this.app, this.pieces = const {}, this.theme});
  final Json blocks;
  /// Without them it is a preview: what is put or typed there is seen, and nothing is sent.
  final Panel? panel; final AppdApp? app;
  final Map<String, PieceBuilder> pieces;
  final Theme? theme;
  /// Another person begins with nothing that was typed, chosen, opened or asked for before.
  @override Widget build(BuildContext context) => _Drawn(this, key: ValueKey(app?.view.who));
}
class _Drawn extends StatefulWidget {
  const _Drawn(this.it, {super.key});
  final Blocks it;
  @override State<_Drawn> createState() => _DrawnState();
}
class _DrawnState extends State<_Drawn> with SingleTickerProviderStateMixin {
  final _stage = Stage();
  late final Ticker _moves;
  @override void initState() { super.initState(); _moves = createTicker((_) { if (!_stage.motion.step()) _moves.stop(); }); _stage.motion.begins = () { if (!_moves.isActive) _moves.start(); }; _stage.focus = () => FocusManager.instance.primaryFocus?.unfocus(); }
  @override void dispose() { _stage..drawn = false..leave(); _moves.dispose(); super.dispose(); }

  @override Widget build(BuildContext context) {
    final it = widget.it, shell = it.app?.view.shell ?? const Json(null), theme = it.theme ?? Theme(shell['theme'], shell['accent'].text), stage = _stage;
    if (stage.theme != theme) stage.theme = theme;
    stage..app = it.app..pieces = it.pieces..media = shell['media'].text..taking = true..asked = it.app?.view.asked ?? false..panel = it.panel..taking = false;
    final blocks = stage.take(it.blocks), still = MediaQuery.disableAnimationsOf(context), dark = MediaQuery.platformBrightnessOf(context) == Brightness.dark;
    stage.motion.still = still;
    return onNothing(LayoutBuilder(builder: (context, room) {
      final around = Around(stage, dark: dark, room: room.maxWidth, still: still, away: it.panel?.away ?? false);
      return Arrange(const InColumn(), _wide, children: [for (final one in blocks) BlockView(one, Within(Letters()), around)]);
    }));
  }
  static final _wide = Style(const Json({'width': '100%'}));
}
