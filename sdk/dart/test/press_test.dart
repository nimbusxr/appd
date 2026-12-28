// What somebody hears of what they pressed, as in sdk/web/test/press.test.mjs, with a device that is made up (made.dart): dart test, in sdk/dart.
import 'dart:async';

import 'package:appd/appd.dart';
import 'package:test/test.dart';

import 'made.dart';

void main() {
  test('done: the words, the answer and the screen come at once', () async {
    final (app, home, device) = await opened(); final pressed = button(home).press({'book': 'Emma', 'reader': 'Ada'}); await soon();
    final asked = device.changes.single;
    expect([button(home).sending, button(home).underway], [true, true]);
    expect(asked.body, {'book': 'Emma', 'to': {'name': 'Ada'}, 'desk': 'one'});
    expect(asked.headers['x-then'], startsWith('desk?have='));
    expect(keys(device), [asked.key]);
    await asked.answers({'book': 'Emma'}, desk('One is lent'));
    expect((await pressed).said, 'Emma is lent');
    expect([drawn(home), button(home).sending, button(home).underway, button(home).outcome is Done, app.view.notice?.said], ['One is lent', false, false, true, 'Emma is lent']);
    expect(keys(device), isEmpty);
  });
  test('refused: in words, as a word, and a reason for each input by the name it was handed over by', () async {
    final (app, home, device) = await opened(); final pressed = button(home).press({'book': 'Emma', 'reader': 'Ada'}); await soon();
    await device.changes.single.answers(refused, desk('Somebody was quicker'), 422);
    final outcome = await pressed as Refused;
    expect([outcome.said, outcome.why, outcome.status, outcome.fields], ['That does not work', 'held', 422, {'book': 'Nobody has it', 'reader': 'Who is that?', 'due': 'Not before today'}]);
    expect([drawn(home), app.view.notice?.what], ['Somebody was quicker', Told.refused]);
  });
  test('kept: whoever pressed hears so at once, and later what the origin decided', () async {
    final (app, home, device) = await opened(); final pressed = button(home).press({'book': 'Emma', 'reader': 'Ada'}); await soon();
    await device.changes.first.answers({'pending': true, 'id': 'c1'}, desk(), 202, {'x-appd-pending': 'c1'});
    final outcome = await pressed;
    expect([outcome is Kept, outcome.change?.id, button(home).sending, button(home).underway, app.view.notice?.what], [true, 'c1', false, true, Told.kept]);
    await Future<void>.delayed(const Duration(milliseconds: 1100));
    // The same request, under the same key: that is how this device is asked what became of it.
    expect([device.changes.last.key, device.changes.length], [device.changes.first.key, 2]);
    await device.changes.last.answers(refused, desk('Not lent'), 409);
    expect([(await outcome.change!.settled as Refused).status, button(home).underway, drawn(home)], [409, false, 'Not lent']);
  });
  test('an answer that is lost, and one of something in appd\'s place: it is asked again, and is still that change', () async {
    final (_, home, device) = await opened(); final pressed = button(home).press({'book': 'Emma'}); await soon();
    await device.changes.single.isLost(); await Future<void>.delayed(const Duration(milliseconds: 500));
    device.changes.last.heard.complete(const Heard(200, {}, '<html>')); await Future<void>.delayed(const Duration(milliseconds: 800));
    expect({for (final one in device.changes) one.key}.length, 1); expect(device.changes.length, 3);
    await device.changes.last.answers({'book': 'Emma'}, desk());
    expect((await pressed).isDone, isTrue);
  });
  test('pressed twice before anything came of it, it is one change; with other values it is another, and comes after it', () async {
    final (_, home, device) = await opened(); final one = button(home).press({'book': 'Emma'}), again = button(home).press({'book': 'Emma'}), other = button(home).press({'book': 'Walden'}); await soon();
    expect(device.changes.length, 1);
    await device.changes.last.answers({'book': 'Emma'}); await soon();
    expect([(await one).said, (await again).said, (device.changes.last.body as Map)['book']], ['Emma is lent', 'Emma is lent', 'Walden']);
    await device.changes.last.answers({'book': 'Walden'}, desk()); expect((await other).said, 'Walden is lent');
  });
  test('where each press counts, five quick ones are five, in their order, and the screen comes with the last', () async {
    final (_, home, device) = await opened(); final all = [for (var i = 0; i < 5; i++) button(home, 2).press()];
    for (var i = 0; i < 5; i++) { await soon(); expect(device.changes.length, i + 1); expect(device.changes.last.headers.containsKey('x-then'), i == 4); await device.changes.last.answers({}, desk('5')); }
    expect((await Future.wait(all)).every((it) => it.isDone), isTrue); expect({for (final one in device.changes) one.key}.length, 5);
  });
  test('what only looks: what is handed over goes into its address, and it has no key', () async {
    final (_, home, device) = await opened(); final pressed = button(home, 3).press({'find': 'a & b'}); await soon();
    expect([device.all.last.to.queryParameters, device.all.last.key], [{'find': 'a & b'}, null]);
    await device.all.last.says({'found': 2}); expect((await pressed as Done).answer['found'].whole, 2);
  });
  test('a press that wants the device\'s owner goes out with their yes, and else nothing was pressed', () async {
    final (app, home, device) = await opened(); var says = Owned.no; app.owner = (_) async => says;
    expect((await button(home, 4).press()).why, 'owner'); expect([device.changes.length, app.view.notice?.what], [0, Told.denied]);
    says = Owned.yes; unawaited(button(home, 4).press()); await soon(); expect(device.changes.length, 1);
  });
  test('somebody signs out: what was not sent yet is not sent in another\'s name, and nothing on the screen is theirs', () async {
    final device = Made()..kept['https://library.example app/main/desk:session'] = 'ada'; final (app, home, _) = await opened(device);
    final one = button(home).press({'book': 'Emma'}), two = button(home).press({'book': 'Walden'}); await soon();
    await app.signed(); await device.changes.single.answers({'book': 'Emma'});
    expect([await one is Unreachable, await two is Unreachable, device.changes.length, home.view.panels.length, home.view.state], [true, true, 1, 0, ScreenState.opening]);
    expect(device.all.last.headers.containsKey('authorization'), isFalse);
  });
}
