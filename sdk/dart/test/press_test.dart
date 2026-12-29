// What somebody hears of what they pressed, as in sdk/web/test/press.test.mjs, with a device that is made up (made.dart): dart test, in sdk/dart.
import 'dart:async';

import 'package:appd/appd.dart';
import 'package:test/test.dart';

import 'made.dart';

void main() {
  test('a device that is cut off, and does not know whose session it is, puts nobody new in their place', () async {
    final (app, home, device) = await opened(); await app.signed('ada'); unawaited(home.load()); await soon();
    Asked read() => device.all.lastWhere((it) => it.method == 'GET' && it.path == 'desk');
    await read().says(desk('For Ada')); final who = app.view.who, handed = {...desk('For anybody'), 'session': {'token': 'visitor'}};
    unawaited(home.load()); await soon(); await read().says(handed, headers: {'x-appd-offline': 'true'});
    expect((app.session, app.view.who, drawn(home)), ('ada', who, 'For anybody'));
    unawaited(home.load()); await soon(); await read().says(handed);
    expect(app.session, 'visitor', reason: 'the origin says that it is over');
  });

  test('whoever signs in has their screen with the answer that let them in, and an older host says only who they are', () async {
    Map<String, Object?> entry(String text, [String session = 'token']) => {...desk(text), 'panels': [{'from': 'main/books', 'id': 'said', 'version': text, 'blocks': [{'text': text}, {'action': {'label': 'Come in', 'method': 'POST', 'path': '/sessions', 'body': {'badge': 7}, 'session': session}}]}]};
    for (final before in ['', 'visitor']) {
      final (app, home, device) = await opened(); unawaited(home.load()); await soon(); await device.all.last.says(entry('For anybody')); await app.signed(before); device.all.clear();
      final comes = button(home).press(); await soon(); final asked = device.changes.single;
      expect([asked.headers['x-then'], asked.headers['x-then-as']], [null, 'token desk'], reason: 'of what the one before had, nothing is said to be here');
      await asked.says({'status': 200, 'answer': {'token': 'ada'}, 'then': entry('For Ada')});
      expect([await comes is Done, app.session, drawn(home), home.view.state], [true, 'ada', 'For Ada', ScreenState.here]);
      expect(device.all, hasLength(1), reason: 'nothing more is asked for it');
      // Refused, somebody is who they were.
      device.all.clear(); final refuses = button(home).press(); await soon(); await device.changes.single.says(refused, status: 422);
      expect([await refuses is Refused, app.session, drawn(home)], [true, 'ada', 'For Ada']);
      device.all.clear(); final again = button(home).press(); await soon(); await device.changes.single.says({'token': 'grace'});
      expect([await again is Done, app.session, device.all.last.method, device.all.last.headers['authorization']], [true, 'grace', 'GET', 'Bearer grace']);
      await device.all.last.says(entry('For Grace', 'clé')); expect(drawn(home), 'For Grace');
      device.all.clear(); unawaited(button(home).press()); await soon();
      expect(device.changes.single.headers.containsKey('x-then-as'), isFalse, reason: 'no header takes that name');
    }
  });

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
  test('what takes longer than three seconds says so, until it is answered; what does not, says nothing', () { final clock = Clock(); return clock.under(() async {
    final (app, home, device) = await opened(); final first = button(home).press({'book': 'Emma', 'reader': 'Ada'}); await soon(); await clock.passes(2900);
    expect([waits(app), button(home).sending], [false, true]);
    await device.changes.last.answers(const {}, desk()); await first; await clock.passes(5000);
    expect(waits(app), false);
    final second = button(home, 2).press(); await soon(); await clock.passes(2900); expect(waits(app), false);
    await clock.passes(200); expect(waits(app), true);
    await device.changes.last.answers(const {}, desk()); await second;
    expect(waits(app), false, reason: 'it goes with the answer');
  }); });
  test('the three seconds begin with the press, also where it waits for one before it', () { final clock = Clock(); return clock.under(() async {
    final (app, home, device) = await opened(); final first = button(home).press({'book': 'Emma', 'reader': 'Ada'}); await soon(); await clock.passes(2000);
    final second = button(home, 2).press(); await soon(); await clock.passes(900);
    await device.changes.last.answers(const {}, desk()); await first; await clock.passes(2000);
    expect([waits(app), device.changes.length], [false, 2], reason: 'it was sent two seconds ago, and pressed 2.9 seconds ago');
    await clock.passes(200); expect(waits(app), true);
    await device.changes.last.answers(const {}, desk()); await second; expect(waits(app), false);
  }); });
  test('where the device knows that there is no connection it says that, and not that it takes a moment longer', () { final clock = Clock(); return clock.under(() async {
    final (app, home, device) = await opened();
    Future<void> cut(bool down) async {
      unawaited(app.ask('GET', 'loans')); await soon(); await device.all.last.says(const {}, headers: down ? {'x-appd-offline': 'true'} : const {});
      await Future<void>.delayed(const Duration(milliseconds: 100));
      await device.all.lastWhere((it) => it.to.path.contains('/_edge/nodes/')).says({'link': down ? 'down' : 'up', 'behind': false, 'components': ['main/desk 1.0.0'], 'outbox': {'pending': 0}});
    }
    final first = button(home).press({'book': 'Emma', 'reader': 'Ada'}); await soon(); await clock.passes(3100); expect(waits(app), true);
    final asked = device.changes.last;
    await cut(true); expect([app.view.link.down, waits(app)], [true, false]);
    final second = button(home, 2).press(); await soon(); await clock.passes(3100); expect(waits(app), false);
    await cut(false); await clock.passes(3100);
    expect([app.view.link.down, waits(app)], [false, false], reason: 'neither is said of what was pressed before');
    await asked.answers({'pending': true, 'id': 'c1'}, desk(), 202, {'x-appd-pending': 'c1'});
    expect([await first is Kept, app.view.notice?.what], [true, Told.kept]);
    unawaited(second);
  }); });
  test('whatever did it died over it, and nobody knows how far it got: that is said, and no refusal; it is not sent again by itself, and pressed again it is that change', () async {
    const said = 'How far it got is not known';
    final (app, home, device) = await opened(); final pressed = button(home).press({'book': 'Emma', 'reader': 'Ada'}); await soon();
    await device.changes.single.answers({'error': {'code': 'HALF_DONE', 'message': said}}, desk('As it is'), 409);
    final outcome = await pressed;
    expect([outcome is Unreachable, outcome.said, button(home).outcome is Unreachable, button(home).underway, drawn(home)], [true, said, true, false, 'As it is']);
    expect([app.view.notice?.what, app.view.notice?.said], [Told.unreachable, said]);
    await Future<void>.delayed(const Duration(milliseconds: 100));
    expect(device.changes.length, 1);
    unawaited(button(home).press({'book': 'Emma', 'reader': 'Ada'})); await soon();
    expect([device.changes.length, device.changes.last.key], [2, device.changes.first.key]);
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
    final (_, home, device) = await opened(); final one = button(home).press({'book': 'Emma'}), again = button(home).press({'book': 'Emma'}); await soon();
    final other = button(home).press({'book': 'Walden'}); await soon();
    expect(device.changes.length, 1);
    await device.changes.last.answers({'book': 'Emma'}); await soon();
    expect([(await one).said, (await again).said, (device.changes.last.body as Map)['book']], ['Emma is lent', 'Emma is lent', 'Walden']);
    await device.changes.last.answers({'book': 'Walden'}, desk()); expect((await other).said, 'Walden is lent');
  });
  test('where each press counts, five quick ones are five: the first goes out at once, the others together with the screen, in their order', () async {
    final (_, home, device) = await opened(); final all = [button(home, 2).press()]; await soon();
    for (var i = 0; i < 4; i++) { all.add(button(home, 2).press()); await soon(); }
    expect(device.changes.length, 1); await device.changes.first.answers({}, desk('1'));
    final list = device.changes.last; expect([device.changes.length, list.to.path, Json(list.body)['scope'].text, list.key, list.headers.containsKey('x-then')], [2, '/app/_together', 'main', null, true]);
    expect([for (final one in list.asks) '${one.method} ${one.path} ${one.body}'], List.filled(4, 'POST /keys {key: 1}'));
    await list.each(List.filled(4, ({}, 200, {})), desk('5'));
    expect([(await Future.wait(all)).every((it) => it.isDone), {device.changes.first.key, for (final one in list.asks) one.key}.length, drawn(home), button(home, 2).underway, device.all.length], [true, 5, '5', false, 2]);
  });
  test('one of several is refused, and only whoever pressed that hears so', () async {
    final (_, home, device) = await opened(); final all = [for (final book in ['Emma', 'Emmy', 'Walden']) button(home).press({'book': book})]; await soon();
    await device.changes.single.each([({'book': 'Emma'}, 200, {}), (refused, 422, {}), ({'book': 'Walden'}, 200, {})], desk('Two are lent'));
    final outcomes = await Future.wait(all);
    expect([outcomes[0].said, outcomes[1].fields['book'], outcomes[2].said, drawn(home), keys(device).isEmpty], ['Emma is lent', 'Nobody has it', 'Walden is lent', 'Two are lent', true]);
  });
  test('what was not begun goes out in the next request, under the key it had; and what an older appd does not take goes one by one', () async {
    final (_, home, device) = await opened(); final all = [for (var i = 0; i < 4; i++) button(home, 2).press()]; await soon();
    final first = device.changes.single; await first.each([({}, 200, {}), ({}, 200, {})], desk('2'));
    final second = device.changes.last; expect([for (final one in second.asks) one.key], [for (final one in first.asks.skip(2)) one.key]);
    await second.says({'error': {'code': 'NO_ROUTE'}}, status: 404);
    for (final one in second.asks) { expect([device.changes.last.key, device.changes.last.path], [one.key, 'keys']); await device.changes.last.answers({}, desk('4')); }
    expect((await Future.wait(all)).every((it) => it.isDone), isTrue);
    unawaited(button(home, 2).press()); unawaited(button(home, 2).press()); await soon(); expect([device.changes.length, device.changes.last.path], [5, 'keys']);
  });
  test('something cannot be done with no connection: what was pressed after it, and what is done aside, is not sent any more', () async {
    final (_, home, device) = await opened(); final all = [for (var i = 0; i < 3; i++) button(home, 2).press(), button(home, 5).press()]; await soon();
    await device.changes.single.each([({}, 200, {}), ({'error': {'code': 'OFFLINE', 'message': 'This needs a connection'}}, 503, {})], desk());
    final outcomes = await Future.wait(all);
    expect([outcomes[0].isDone, outcomes[1].said, outcomes[2] is Unreachable, outcomes[3] is Unreachable, device.changes.length], [true, 'This needs a connection', true, true, 1]);
  });
  test('nobody answers several, and the app is opened again: each of them is still that change, until it is answered', () async {
    final (_, home, device) = await opened(); void both(Screen on) { for (final book in ['Emma', 'Walden']) { unawaited(button(on).press({'book': book})); } }
    both(home); await soon(); final was = [for (final one in device.changes.single.asks) one.key]; expect(keys(device), was);
    device.all.clear(); final (_, after, _) = await opened(device); both(after); await soon();
    expect([for (final one in device.changes.single.asks) one.key], was);
    await device.changes.single.each([({}, 200, {}), ({'pending': true, 'id': 'c1'}, 202, {'x-appd-pending': 'c1'})], desk());
    expect(keys(device), [was.last], reason: 'the first is answered, and the second is kept');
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
