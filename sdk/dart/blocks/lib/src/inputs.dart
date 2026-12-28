import 'package:appd/appd.dart' show Json, same;
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

import 'block.dart';
import 'block_view.dart';
import 'stage.dart';
import 'style.dart' show Letters;
import 'words.dart';

/// What an input has once this stands in it (the cases: sdk/schemas/typed.json). A number is one as soon as it can be read as one, "3." too, and a comma is a point; but "1,000" is a
/// thousand to one person and one to another. That, a word and nothing at all stay as they were typed. (A field that has nothing and stands empty was emptied by nobody: a press did it.)
Object? read(String text, String kind, Object? was) {
  if (text.isEmpty && was == null) return null;
  final said = text.trim();
  if (kind != 'number' || !_number.hasMatch(said)) return text;
  final it = double.parse(said.replaceAll(',', '.'));
  return it == it.roundToDouble() && it.abs() < 1e15 ? it.toInt() : it;
}
final _number = RegExp(r'^(?![-+]?[1-9][0-9]{0,2},[0-9]{3}$)[-+]?([0-9]+([.,][0-9]*)?|[.,][0-9]+)$');

/// Something to type, or a day to choose. Its label is heard; who wants it seen puts a text over it.
class Typed extends StatefulWidget {
  const Typed(this.block, this.letters, this.around, {super.key});
  final Block block; final Letters letters; final Around around;
  @override State<Typed> createState() => _TypedState();
}
class _TypedState extends State<Typed> {
  Stage get _stage => widget.around.stage;
  String get _name => widget.block.name!;
  String get _kind => widget.block.it['kind'].text;
  late Entry _entry = _stage.entries.entry(_name);
  late final _text = TextEditingController(text: Json(_entry.value).text), _at = FocusNode();
  @override void initState() { super.initState(); _entry.addListener(_other); _at.addListener(_typing); }
  @override void didUpdateWidget(Typed was) { super.didUpdateWidget(was); final now = _stage.entries.entry(_name); if (!identical(now, _entry)) { _entry.removeListener(_other); _entry = now..addListener(_other); _other(); } }
  @override void dispose() { _entry.removeListener(_other); if (_stage.entries.typing == _name) _stage.entries.typing = null; _at.dispose(); _text.dispose(); super.dispose(); }
  void _typing() { final entries = _stage.entries; if (_at.hasFocus) { entries.typing = _name; } else if (entries.typing == _name) { entries.typing = null; } }
  // As it is typed: "3." is no number yet, and must stay there all the same.
  void _other() { if (_kind == 'date') { setState(() {}); } else if (!same(read(_text.text, _kind, _entry.value), _entry.value)) { _text.text = Json(_entry.value).text; } }
  void _put(Object? value) => _stage.entries.put(_name, value, _stage.panel, typed: true);
  void _done() { _at.unfocus(); if (!widget.block.press.isNull) _stage.does(widget.block.press); }

  @override Widget build(BuildContext context) {
    final color = widget.around.color(widget.letters.color), letters = widget.letters.style(color), soft = letters.copyWith(color: widget.around.word('soft')), placeholder = widget.block.it['placeholder'].text;
    final hidden = _kind == 'password' || _kind == 'pin';
    if (_kind == 'date') {
      final day = DateTime.tryParse(Json(_entry.value).text), here = Localizations.maybeLocaleOf(context)?.toString() ?? 'en_US';
      return Semantics(button: true, label: widget.block.label, child: GestureDetector(onTap: () async {
        final it = await showDatePicker(context: context, initialDate: day ?? DateTime.now(), firstDate: DateTime(1900), lastDate: DateTime(2200));
        if (it == null) return;
        _put(it.toIso8601String().substring(0, 10));
        if (!widget.block.press.isNull) _stage.does(widget.block.press);
      }, child: Text(day == null ? placeholder : dayAs(day, here), style: day == null ? soft : letters)));
    }
    return Semantics(label: widget.block.label, child: TextField(
      controller: _text, focusNode: _at, style: letters, cursorColor: widget.around.word('accent'), obscureText: hidden, autocorrect: !hidden && _kind != 'email' && _kind != 'digits', enableSuggestions: !hidden,
      minLines: _kind == 'long' ? 3 : null, maxLines: _kind == 'long' ? null : 1, textInputAction: _kind == 'long' ? TextInputAction.newline : TextInputAction.done,
      // What a password manager goes by. A PIN is none that this device should keep: whoever comes next may be somebody else.
      autofillHints: switch (_kind) { 'email' => const [AutofillHints.username, AutofillHints.email], 'password' => const [AutofillHints.password], _ => null },
      keyboardType: switch (_kind) { 'email' => TextInputType.emailAddress, 'number' => const TextInputType.numberWithOptions(decimal: true), 'digits' || 'pin' => TextInputType.number, 'long' => TextInputType.multiline, _ => TextInputType.text },
      inputFormatters: _kind == 'digits' || _kind == 'pin' ? [FilteringTextInputFormatter.digitsOnly] : null,
      decoration: InputDecoration.collapsed(hintText: placeholder, hintStyle: soft), onChanged: (it) => _put(read(it, _kind, _entry.value)), onSubmitted: (_) => _done(),
    ));
  }
}

/// A switch, a slider, or one of several.
class Chosen extends StatelessWidget {
  const Chosen(this.block, this.letters, this.around, {super.key});
  final Block block; final Letters letters; final Around around;
  void _choose(Object? value) { around.stage.entries.put(block.name!, value, around.stage.panel); if (!block.press.isNull) around.stage.does(block.press); }
  @override Widget build(BuildContext context) => ListenableBuilder(listenable: around.stage.entries.entry(block.name!), builder: (context, _) {
    final stage = around.stage, it = block.it, now = stage.entries.value(block.name!), accent = around.word('accent');
    return Semantics(label: block.label, child: switch (block.kind) {
      Kind.switches => Switch.adaptive(value: now == true, onChanged: _choose, activeTrackColor: accent),
      Kind.slider => () {
        final least = it['min'].number ?? 0, said = it['max'].number ?? 100, most = said > least ? said : least + 0.001, step = it['step'].number ?? (most - least) / 100;
        // It moves with the finger, and asks once it is let go.
        return Slider.adaptive(value: (Json(now).number ?? least).clamp(least, most).toDouble(), min: least, max: most, activeColor: accent, onChanged: (at) => stage.entries.put(block.name!, least + ((at - least) / step).round() * step, stage.panel), onChangeEnd: (_) { if (!block.press.isNull) stage.does(block.press); });
      }(),
      _ => PopupMenuButton<Object?>(
        onSelected: _choose, itemBuilder: (context) => [for (final one in it['options'].list) PopupMenuItem(value: one['value'].value, child: Text(one['label'].text))],
        child: Text('${it['options'].list.where((one) => same(one['value'].value, now)).firstOrNull?['label'].text ?? '…'}  ▾', style: letters.style(accent)),
      ),
    });
  });
}

/// A picture, from where the application keeps its own or from anywhere. Where nothing says how tall it is, it is as tall as the picture is for its width.
class Picture extends StatelessWidget {
  const Picture(this.it, this.media, {super.key});
  final Json it; final String media;
  @override Widget build(BuildContext context) {
    final source = it['source'].text, url = source.contains(':') ? source : '$media/$source-1280.webp', fit = switch (it['fit'].text) { 'contain' => BoxFit.contain, 'fill' => BoxFit.fill, _ => BoxFit.cover };
    Widget nothing(BuildContext context, Object error, StackTrace? trace) => const SizedBox.shrink();
    // One that is written into the page itself.
    if (url.startsWith('data:')) { try { return Image.memory(UriData.parse(url).contentAsBytes(), fit: fit, errorBuilder: nothing, gaplessPlayback: true); } on FormatException { return const SizedBox.shrink(); } }
    return Image.network(url, fit: fit, errorBuilder: nothing, gaplessPlayback: true, excludeFromSemantics: true, frameBuilder: (context, child, frame, at) => at ? child : AnimatedOpacity(opacity: frame == null ? 0 : 1, duration: const Duration(milliseconds: 200), child: child));
  }
}
