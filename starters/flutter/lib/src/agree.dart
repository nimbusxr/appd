import 'dart:async';

import 'package:flutter/cupertino.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

/// Asks whether somebody agrees to a sentence, before their device signs something for them. [yes] and [no] are the two answers.
///
/// It lies over everything that the app shows, and what a component would open meanwhile waits until it is answered. An answer counts from half a
/// second after it is there, or a finger that was about to press something else would have given it; Escape and the device's way back are a no.
/// [accent]: the colour of the application's own buttons.
Future<bool> asksWhether(BuildContext context, String sentence, {required String yes, required String no, Color? accent}) async {
  final light = MediaQuery.platformBrightnessOf(context), theme = ThemeData(colorScheme: ColorScheme.fromSeed(seedColor: accent ?? const Color(0xff1d4ed8), primary: accent, brightness: light));
  return await showDialog<bool>(context: context, barrierDismissible: false, useRootNavigator: true, builder: (context) => Theme(data: theme, child: _Question(sentence, yes, no))) ?? false;
}

class _Question extends StatefulWidget {
  const _Question(this.sentence, this.yes, this.no);
  final String sentence, yes, no;
  @override State<_Question> createState() => _QuestionState();
}
class _QuestionState extends State<_Question> {
  bool _counts = false; late final Timer _soon;
  @override void initState() { super.initState(); _soon = Timer(const Duration(milliseconds: 500), () => setState(() => _counts = true)); }
  @override void dispose() { _soon.cancel(); super.dispose(); }
  @override Widget build(BuildContext context) {
    void says(bool it) => Navigator.of(context).pop(it);
    Widget answer(String text, VoidCallback? does, {bool first = false}) => defaultTargetPlatform == TargetPlatform.iOS ? CupertinoDialogAction(onPressed: does, isDefaultAction: first, child: Text(text)) : TextButton(onPressed: does, child: Text(text));
    return CallbackShortcuts(bindings: {const SingleActivator(LogicalKeyboardKey.escape): () => says(false)}, child: Focus(autofocus: true, skipTraversal: true, child: AlertDialog.adaptive(content: Text(widget.sentence), actions: [answer(widget.no, _counts ? () => says(false) : null), answer(widget.yes, _counts ? () => says(true) : null, first: true)])));
  }
}
