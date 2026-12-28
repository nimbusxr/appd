import 'package:appd/appd.dart' show Json;
import 'package:flutter/material.dart';

import 'arrange.dart';
import 'block.dart';
import 'block_view.dart';
import 'style.dart';

/// What lies over the whole screen: a sheet, a question. It takes no room where it is said, and what is behind it is out of reach. It goes
/// when its `show` says so, and never by itself.
class Over extends StatefulWidget {
  const Over(this.block, this.within, this.around, {super.key, required this.there});
  final Block block; final Within within; final Around around; final bool there;
  @override State<Over> createState() => _OverState();
}
class _OverState extends State<Over> with SingleTickerProviderStateMixin {
  /// It comes and goes in as long as its block says.
  late final AnimationController _seen;
  late final ValueNotifier<Over> _now;
  _Way? _way;
  @override void initState() { super.initState(); _seen = AnimationController(vsync: this); _now = ValueNotifier(widget); if (widget.there) _goes(); }
  @override void didUpdateWidget(Over was) { super.didUpdateWidget(was); WidgetsBinding.instance.addPostFrameCallback((_) { if (mounted) _now.value = widget; }); if (was.there != widget.there) _goes(); }
  void _goes() => WidgetsBinding.instance.addPostFrameCallback((_) async {
    if (!mounted) return;
    final takes = widget.around.motion(widget.block.motion);
    if (widget.there && _way == null) Navigator.of(context, rootNavigator: true).push(_way = _Way(_now, _seen));
    if (takes == Duration.zero) { _seen.value = widget.there ? 1 : 0; } else { _seen.duration = takes; await _seen.animateTo(widget.there ? 1 : 0, curve: Curves.ease).orCancel.catchError((_) {}); }
    if (mounted && !widget.there && _seen.value == 0) _ends();
  });
  void _ends() { final way = _way; _way = null; if (way != null && way.isActive) way.navigator?.removeRoute(way); }
  @override void dispose() { final way = _way; WidgetsBinding.instance.addPostFrameCallback((_) { if (way != null && way.isActive) way.navigator?.removeRoute(way); _seen.dispose(); _now.dispose(); }); super.dispose(); }
  @override Widget build(BuildContext context) => const SizedBox.shrink();
}

/// Nothing behind it is touched, or heard, and the device's way back is its own.
class _Way extends PopupRoute<void> {
  _Way(this.now, this.seen);
  final ValueNotifier<Over> now; final Animation<double> seen;
  @override Color? get barrierColor => null;
  @override bool get barrierDismissible => false;
  @override String? get barrierLabel => null;
  @override Duration get transitionDuration => Duration.zero;
  @override Widget buildPage(BuildContext context, Animation<double> animation, Animation<double> secondaryAnimation) => ValueListenableBuilder(valueListenable: now, builder: (context, it, _) => _Content(it, seen));
}
class _Content extends StatelessWidget {
  const _Content(this.it, this.seen);
  final Over it; final Animation<double> seen;
  @override Widget build(BuildContext context) {
    final Over(:block, :within, :around) = it; final stage = around.stage, style = block.style(0), letters = within.letters.within(style, stage.theme), close = does(block.it['close']);
    void closes() { if (!close.isNull) stage.does(close); }
    return PopScope(canPop: false, onPopInvokedWithResult: (gone, _) { if (!gone) closes(); }, child: onNothing(FadeTransition(opacity: seen, child: Semantics(
      scopesRoute: true, namesRoute: block.label.isNotEmpty, label: block.label.isEmpty ? null : block.label, explicitChildNodes: true,
      child: Stack(fit: StackFit.expand, children: [
        // Beside all that is in it: what only darkens the screen is no more than that.
        GestureDetector(onTap: closes, behavior: HitTestBehavior.opaque, excludeFromSemantics: true),
        Arrange(const InLayers(), style, letters: letters.align, children: [for (final one in block.children) _one(one, style, Within(letters, over: true, rim: (top: true, bottom: true)), around)]),
      ]),
    ))));
  }
  static Widget _one(Block one, Style style, Within inner, Around around) {
    final said = Style.of(one.json['style']);
    if ((said.alignSelf ?? style.alignItems) != 'center') return BlockView(one, inner.handing(Kind.layers, style, one, first: true, last: true), around);
    // What stands in the middle is in the middle of what is free.
    return Placing(key: ObjectKey(one.mark), spot: Spot(Style(Json({'alignSelf': 'stretch'}))), child: Rimmed((top: true, bottom: true), child: Arrange(const InLayers(), Style.none, children: [BlockView(one, inner.and(rim: noRim), around)])));
  }
}
