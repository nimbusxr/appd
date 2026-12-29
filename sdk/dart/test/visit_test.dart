// A press that takes somebody to an address outside, and what they come back with, as in sdk/web/test/visit.test.mjs, with a device that is made up
// (made.dart): dart test, in sdk/dart.
import 'dart:async';
import 'dart:io';

import 'package:appd/appd.dart';
import 'package:appd/src/visit.dart';
import 'package:test/test.dart';

import 'made.dart';

const came = {r'$value': 'came'};
const paper = {'label': 'Sign the paper', 'method': 'POST', 'path': '/papers', 'body': {'loan': 'l-7', 'as': {r'$value': 'as'}, 'came': came}, 'go': 'loan/{loan}', 'visit': {'to': 'https://sign.example/start?return={back}', 'came': 'came'}};
const fee = {'label': 'Pay the fee', 'method': 'POST', 'path': '/fees', 'body': {'loan': 'l-7', 'came': came}, 'done': 'Paid', 'visit': {'to': '{address}', 'came': 'came'}};
Map<String, Object?> page([String text = 'home']) => {...desk(text), 'panels': [{'from': 'main/books', 'id': 'said', 'version': text, 'blocks': [{'text': text}, {'action': paper}, {'action': fee}]}]};
const back = {'at': 'library:/back', 'said': {'paid': 'yes'}};

/// An app whose person comes back to this address, or closes it; and where they were led.
Future<(AppdApp, Screen, Made, List<String>)> led([Future<String?> Function()? comes]) async {
  final device = Made(), app = AppdApp('https://library.example/app/main/desk', device: device), home = app.screen(app.home), went = <String>[];
  app.visits = Visits('library:/back', (to) { went.add('$to'); return comes?.call() ?? Future.value('library:/back?paid=yes'); });
  addTearDown(app.close); home.listen(() {}); await soon(); await device.all.last.says(page()); device.all.clear();
  return (app, home, device, went);
}
Json only(Object? body) => Json(body);

void main() {
  final cases = Json.of(File('../schemas/visits.json').readAsStringSync());
  for (final one in cases['leads'].list) {
    test('where it leads: ${one['name'].text}', () {
      final visit = Visit.of(only({'to': one['to'].value, 'came': 'came'}))!;
      expect([visit.asksFirst, visit.leads(one['back'].text, one['answer'])], [one['asks'].isTrue, one['is'].value]);
    });
  }
  for (final one in cases['came'].list) { test('what they came back with: ${one['name'].text}', () => expect(Visit.brought(one['address'].text, one['back'].text), one['is'].value)); }

  test('the address is known: nobody is asked for anything before they leave, and it is sent once they are back', () async {
    final answer = Completer<String?>(); final (app, home, device, went) = await led(() => answer.future); final goes = <String>[];
    app.onGo = (place) => goes.add(place.address);
    final pressed = button(home).press({'as': 'Ada'}); await soon();
    expect([went, device.all, button(home).sending], [['https://sign.example/start?return=library%3A%2Fback'], isEmpty, true]);
    unawaited(button(home).press({'as': 'Ada'})); await soon();
    answer.complete('library:/back?paid=yes'); await soon();
    expect([went.length, device.all.single.body], [1, {'loan': 'l-7', 'as': 'Ada', 'came': back}]);
    // (And while it is sent, it is still that one.)
    unawaited(button(home).press({'as': 'Ada'})); await soon(); expect(went.length, 1);
    await device.all.single.answers({'loan': 'l-7'});
    expect([(await pressed).isDone, goes], [true, ['loan/l-7']]);
  });
  test('whoever is outside waits for nothing here: three seconds count until they leave, and anew once they are back', () { final clock = Clock(); return clock.under(() async {
    final answer = Completer<String?>(); final (app, home, device, went) = await led(() => answer.future);
    final pressed = button(home, 2).press(); await soon(); await clock.passes(3100); expect(waits(app), true, reason: 'nobody says where to yet');
    await device.all.single.answers({'address': 'https://pay.example/c/7'}); expect([went.length, waits(app)], [1, false]);
    await clock.passes(60000); expect(waits(app), false);
    answer.complete('library:/back?paid=yes'); await soon(); await clock.passes(2900); expect([device.all.length, waits(app)], [2, false]);
    await clock.passes(200); expect(waits(app), true);
    await device.all.last.answers({'paid': true}, page()); expect([(await pressed).isDone, app.view.notice?.what], [true, Told.done]);
  }); });
  test('whoever left at once is not told to wait for that', () { final clock = Clock(); return clock.under(() async {
    final (app, home, _, went) = await led(() => Completer<String?>().future);
    unawaited(button(home).press({'as': 'Ada'})); await soon(); await clock.passes(4000); expect([went.length, waits(app)], [1, false]);
  }); });
  test('only the answer has the address: one press asks for it, takes them there and is sent once more', () async {
    final (app, home, device, went) = await led(); final pressed = button(home, 2).press(); await soon();
    expect([device.all.single.body, device.all.single.headers.containsKey('x-then')], [{'loan': 'l-7', 'came': {'at': 'library:/back'}}, false]);
    await device.all.single.answers({'address': 'https://pay.example/c/7'});
    expect([went, device.all.length, device.all.last.body, device.all.last.headers.containsKey('x-then')], [['https://pay.example/c/7'], 2, {'loan': 'l-7', 'came': back}, true]);
    expect(device.all.last.key, isNot(device.all.first.key));
    await device.all.last.answers({'paid': true}, page('Paid it is'));
    expect([(await pressed).isDone, app.view.notice?.said, drawn(home), device.all.length], [true, 'Paid', 'Paid it is', 2]);
  });
  test('the connection went while they were outside: what they came back with is kept, and that is said', () async {
    final (_, home, device, _) = await led(); final pressed = button(home, 2).press(); await soon();
    await device.all.single.answers({'address': 'https://pay.example/c/7'});
    await device.all.last.answers({'pending': true, 'id': 'c1'}, page(), 202, {'x-appd-offline': 'true', 'x-appd-pending': 'c1'});
    expect((await pressed), isA<Kept>());
  });
  test('an answer without an address: there was nothing to do outside', () async {
    final (_, home, device, went) = await led(); final pressed = button(home, 2).press(); await soon();
    await device.all.single.answers({'paid': true});
    expect([(await pressed).isDone, went], [true, isEmpty]);
  });
  test('they closed it: nothing was pressed, nothing is said, and the button is as it was', () async {
    final (app, home, device, went) = await led(() async => null); final no = await button(home).press({'as': 'Ada'}) as Refused;
    expect([no.why, no.status, went.length, device.all, app.view.notice, button(home).underway, app.note], ['visit', 0, 1, isEmpty, null, false, '']);
  });
  test('an address that is no page is not opened, and without a way to open one nothing is sent', () async {
    final (app, home, device, went) = await led(); final pressed = button(home, 2).press(); await soon();
    await device.all.single.answers({'address': 'tel:911'});
    expect([(await pressed).why, went, app.view.notice?.what], ['visit', isEmpty, Told.refused]);
    device.all.clear(); app.visits = null;
    expect([(await button(home, 2).press()).why, app.view.notice?.what, device.all], ['visit', Told.unasked, isEmpty]);
  });
  test('what a page hands over under that name is not what they came back with', () async {
    final (_, home, device, _) = await led(); unawaited(button(home).press({'as': 'Ada', 'came': {'said': {'paid': 'typed'}}})); await soon(); await soon();
    expect(device.all.single.body, {'loan': 'l-7', 'as': 'Ada', 'came': back});
  });

  /// They leave, the phone ends the app, and somebody opens it again.
  Future<(Made, List<String>)> ended(String? address, [String Function(String)? meanwhile]) async {
    final (app, home, device, _) = await led(() => Completer<String?>().future); unawaited(button(home).press({'as': 'Ada'})); await soon();
    app.close(); device.all.clear();
    if (meanwhile != null) { final name = device.kept.keys.singleWhere((it) => it.endsWith('visit')); device.kept[name] = meanwhile(device.kept[name]!); }
    final again = AppdApp('https://library.example/app/main/desk', device: device), goes = <String>[]; addTearDown(again.close);
    again..onGo = ((place) => goes.add(place.address))..visits = Visits('library:/back', (_) async => null, came: () async => address);
    again.screen(again.home).listen(() {}); await soon();
    return (device, goes);
  }
  test('the phone ended the app meanwhile: what they had pressed is sent when they are back', () async {
    final (device, goes) = await ended('library:/back?paid=yes');
    expect(device.changes.single.body, {'loan': 'l-7', 'as': 'Ada', 'came': back});
    await device.changes.single.answers({'loan': 'l-7'});
    expect([goes, device.kept.keys.where((it) => it.endsWith('visit'))], [['loan/l-7'], isEmpty]);
  });
  test('it had ended the app, and they closed it, an hour has gone by, or somebody else is here: nothing is sent', () async {
    for (final (address, meanwhile) in <(String?, String Function(String)?)>[(null, null), ('library:/back?paid=yes', (it) => it.replaceFirst(RegExp(r'"at":\d+'), '"at":1')), ('library:/back?paid=yes', (it) => it.replaceFirst('"whose":""', '"whose":"ada"'))]) {
      final (device, _) = await ended(address, meanwhile);
      expect([device.changes, device.kept.keys.where((it) => it.endsWith('visit'))], [isEmpty, isEmpty]);
    }
  });
}
