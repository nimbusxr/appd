import 'dart:async';
import 'dart:math';

import 'package:appd/appd.dart' show Json;
import 'package:flutter/material.dart' show SelectionArea;
import 'package:flutter/widgets.dart';
import 'package:intl/date_symbol_data_local.dart';
import 'package:intl/intl.dart';

import 'block_view.dart';
import 'style.dart';

/// Letters, in one way or in several.
class Words extends StatelessWidget {
  const Words(this.it, this.style, this.color, this.letters, this.around, {super.key});
  final Json it; final Style style; final Color color; final Letters letters; final Around around;

  @override Widget build(BuildContext context) {
    final entries = around.stage.entries, names = {for (final one in [it, ...it['spans'].list]) ?one[r'$value'].word}, notes = [it, ...it['spans'].list].any((one) => !one[r'$refusal'].isNull || !one[r'$agreed'].isNull);
    if (names.isEmpty && !notes) return _drawn(context);
    return ListenableBuilder(listenable: Listenable.merge([for (final name in names) entries.entry(name), if (notes) around.stage.note]), builder: (context, _) => _drawn(context));
  }
  Widget _drawn(BuildContext context) {
    final here = Localizations.maybeLocaleOf(context)?.toString() ?? 'en_US', lines = it['lines'].whole;
    final text = Text.rich(
      it['spans'].isNull ? TextSpan(text: _words(it, here)) : TextSpan(children: [for (final span in it['spans'].list) () {
        final own = Style.of(span['style']), inner = letters.within(own, around.stage.theme);
        return TextSpan(text: _words(span, here), style: own.all.entries.isEmpty ? null : inner.style(own.color == null && own.textStyle == null ? color : around.color(inner.color), decoration: own.decoration, ground: own.background == null ? null : around.color(own.background)));
      }()]),
      style: letters.style(color, decoration: style.decoration), textAlign: letters.textAlign, maxLines: lines == null ? null : max(1, lines), overflow: lines == null ? TextOverflow.clip : TextOverflow.ellipsis,
    );
    return it['selectable'].isTrue ? SelectionArea(child: text) : text;
  }
  /// What is said, what somebody chose, why an input was refused, what somebody agreed to; or a number or a time, as the person reads them.
  String _words(Json it, String here) {
    final stage = around.stage, format = it['format'].text;
    if (it[r'$value'].word case final name?) return Json(stage.entries.value(name)).text;
    if (it[r'$refusal'].word case final name?) return stage.refusal(name) ?? '';
    if (it[r'$agreed'].word case final id?) return stage.panel?.handed(id).agrees ?? '';
    if (it['number'].number case final number?) {
      final money = it['currency'].text, sign = money.isEmpty ? null : NumberFormat.simpleCurrency(locale: here, name: money);
      if (format == 'compact') return '${sign?.currencySymbol ?? ''}${NumberFormat.compact(locale: here).format(number)}';
      return (sign ?? NumberFormat.decimalPattern(here)).format(number);
    }
    // A day is the same day everywhere: no time zone has a part in it.
    if (!it['date'].isNull) { final day = DateTime.tryParse(it['date'].text); return day == null ? '' : format == 'day' ? dayBy(day, DateTime.now(), here) : dayAs(day, here); }
    final time = it['time'].whole; if (time == null) return it['value'].text;
    final at = DateTime.fromMillisecondsSinceEpoch(time); _knows();
    // (Flutter has no words for "3 min ago" in a person's language: for now it says when that was.)
    return switch (format) { 'time' => DateFormat.jm(here).format(at), 'date' => dayAs(at, here), 'day' => dayBy(at, DateTime.now(), here), _ => DateFormat.yMMMd(here).add_jm().format(at) };
  }
}
bool _known = false;
void _knows() { if (!_known) { _known = true; unawaited(initializeDateFormatting()); } }
String dayAs(DateTime day, String here) { _knows(); return DateFormat.yMMMd(here).format(day); }
/// The same with its year only where that is not this one: `now` is what clocks show where the reader is (the cases: sdk/schemas/days.json).
String dayBy(DateTime day, DateTime now, String here) { if (day.year != now.year) return dayAs(day, here); _knows(); return DateFormat.MMMd(here).format(day); }
