// A press that the device signs instead of sending it, and what one device hands another, as in sdk/web/test/signed.test.mjs, with a device that is made
// up (made.dart): dart test, in sdk/dart.
import 'dart:async';

import 'package:appd/appd.dart';
import 'package:test/test.dart';

import 'made.dart';

const sentence = 'Hand back Emma at the main library';
const back = {'label': 'Hand it back', 'method': 'POST', 'path': '/returns', 'body': {'loan': {r'$value': 'loan'}}, 'sign': {'agrees': sentence, 'holds': '10m', 'records': ['main/loan/l-7'], 'into': 'code', 'came': 'slip'}};
const other = {'label': 'Say so', 'method': 'POST', 'path': '/notes', 'body': {'own': {r'$value': 'code'}, 'same': {r'$value': 'said/code'}, 'note': 'A'}};
Map<String, Object?> page() => {...desk(), 'shell': {'kind': 'desk', 'brand': 'Library', 'home': 'home', 'shown': 'handed'}, 'panels': [{'from': 'main/books', 'id': 'said', 'version': '1', 'blocks': [{'action': back}, {'action': other}, {'action': {'label': 'Find', 'method': 'GET', 'path': '/books', 'body': {'find': {r'$value': 'find'}}}}]}]};

/// A device that carries the application: its node answers what is asked of it.
class Carries extends Made {
  final signed = <Json>[]; final read = <String>[]; String? cannot; int holds = 600000; var presented = <Map<String, Object?>>[]; Object? slip; String? did;
  @override Future<Heard> ask(String method, Uri to, Map<String, String> headers, String? body, {Over? over}) {
    final it = super.ask(method, to, headers, body, over: over), asked = all.last, path = to.path.split('/app/main/').last, said = Json(asked.body);
    switch ('$method ${path.split('/').first}') {
      case 'GET desk': unawaited(asked.says(page()));
      case 'GET _present': unawaited(asked.says({'presentations': presented}));
      case 'GET _shown': unawaited(asked.says({'agrees': sentence, 'slip': did == null ? null : {'code': did}}));
      case 'POST _read': read.add(said['code'].text); unawaited(asked.says(said['code'].text == 'APPD1:SLIP' ? {'slip': slip} : {'shown': {'id': '7'}}, status: 201));
      case 'POST _present' when cannot != null: unawaited(asked.says({'error': {'message': cannot, 'code': 'NO_NODE'}}, status: 404));
      case 'POST _present':
        signed.add(said); final now = DateTime.now().millisecondsSinceEpoch;
        final id = 's${signed.length}'; presented = [{'id': id, 'for': said['for'].value, 'slip': null}, ...presented];
        unawaited(asked.says({'id': id, 'for': said['for'].value, 'agrees': said['agrees'].value, 'made': now, 'expires': now + holds, 'code': 'APPD1:S1'}, status: 201));
      case _ when path.startsWith('/_edge/'): unawaited(asked.says({}));
    }
    return it;
  }
  void answers(String says) { slip = {'consent': 's1', 'says': says}; presented = [{...presented.single, 'slip': slip}]; }
}
/// An app that asks its device's node, with somebody at it who says this to every question.
Future<(AppdApp, Screen, Carries, List<String>)> carried([Future<bool> Function()? says, Carries? on]) async {
  final device = on ?? Carries(), app = AppdApp('https://library.example/@phone/app/main/desk', device: device), home = app.screen(app.home), asked = <String>[];
  app.agree = (sentence) { asked.add(sentence); return says?.call() ?? Future.value(true); };
  addTearDown(app.close); home.listen(() {}); await soon(); await soon(); device.all.clear();
  return (app, home, device, asked);
}
Panel panel(Screen on) => on.view.panels.first;
Action button(Screen on, [int which = 0]) => panel(on).action(panel(on).pieces[which]['action']);

void main() {
  test('nothing is signed without a yes, and nothing without a way to ask', () async {
    final (app, home, device, asked) = await carried(() async => false);
    final no = await button(home).press({'loan': 'l-7'}) as Refused;
    expect([no.why, no.status, asked, app.view.notice], ['agrees', 0, [sentence], null]);
    app.agree = null;
    expect((await button(home).press({'loan': 'l-7'})).isDone, isFalse);
    expect([app.view.notice?.what, device.signed], [Told.unasked, isEmpty]);
  });
  test('a yes has the device sign exactly this request, in the screen\'s own scope, and nothing is sent', () async {
    final (_, home, device, _) = await carried(); final done = await button(home).press({'loan': 'l-7'}) as Done;
    expect(device.signed.single.value, {'for': {'scope': 'main', 'method': 'POST', 'path': '/returns', 'body': {'loan': 'l-7'}}, 'agrees': sentence, 'holds': '10m', 'records': ['main/loan/l-7']});
    expect([panel(home).signed, done.answer['id'].text, done.answer['code'].isNull, button(home).underway], [{'code': 'APPD1:S1'}, 's1', true, false]);
    expect(device.changes.where((it) => it.to.path.endsWith('/returns')), isEmpty);
  });
  test('while somebody is asked the app knows it, and what was asked is what is signed', () async {
    final says = Completer<bool>(); final (app, home, device, _) = await carried(() => says.future);
    panel(home).put('loan', 'l-7'); final pressed = button(home).press(); await soon();
    expect([app.view.asked, button(home).sending], [true, true]);
    panel(home).put('loan', 'l-8'); says.complete(true);
    expect([(await pressed).isDone, app.view.asked, device.signed.single.at('for.body.loan').text], [true, false, 'l-7']);
  });
  test('a yes of somebody who is not here any more signs nothing', () async {
    final says = Completer<bool>(); final (app, home, device, _) = await carried(() => says.future);
    await app.signed('ada'); await soon();
    final pressed = button(home).press({'loan': 'l-7'}); await soon();
    await app.signed('grace'); says.complete(true);
    expect([await pressed is Unreachable, device.signed], [true, isEmpty]);
  });
  test('the owner is asked for after the sentence, and without them nothing is signed', () async {
    final (app, home, device, asked) = await carried(); app.owner = (reason) async { asked.add(reason); return Owned.no; };
    final said = panel(home).pieces.first['action'], no = await panel(home).action(Json({...said.value as Map, 'owner': 'To hand it back'})).press({'loan': 'l-7'}) as Refused;
    expect([no.why, asked, device.signed], ['owner', [sentence, 'To hand it back'], isEmpty]);
  });
  test('a device that cannot sign says why, for the field of that name', () async {
    final (app, home, device, _) = await carried(); device.cannot = 'Only a device that carries the application can do this';
    final no = await button(home).press({'loan': 'l-7'}) as Refused;
    expect([no.fields, no.status, panel(home).signed, app.view.notice?.said], [{'code': device.cannot}, 404, isEmpty, device.cannot]);
  });
  test('no request takes along what was signed, and nobody else changes it', () async {
    final (_, home, device, _) = await carried(); panel(home).put('code', 'before');
    await button(home).press({'loan': 'l-7'}); panel(home).put('code', 'other');
    unawaited(button(home, 1).press()); await soon();
    expect([device.changes.last.body, panel(home).signed], [{'own': null, 'same': null, 'note': 'A'}, {'code': 'APPD1:S1'}]);
  });
  test('it is gone when its time is over', () async {
    final (_, home, device, _) = await carried(); device.holds = 200;
    await button(home).press({'loan': 'l-7'}); expect(panel(home).signed, isNotEmpty);
    await Future<void>.delayed(const Duration(milliseconds: 300)); expect(panel(home).signed, isEmpty);
  });
  test('what the other device said to it stands where the component wants it, and after the app was opened again', () async {
    final (app, home, device, _) = await carried(); await button(home).press({'loan': 'l-7'}); device.answers('Emma is back');
    expect(panel(home).takes('APPD1:SLIP'), isTrue); await soon(); await soon();
    expect([panel(home).signed, app.view.notice?.what], [{'slip': 'Emma is back'}, Told.read]);
    // (Signed once more, and not answered: what was said to the first still holds.)
    await button(home).press({'loan': 'l-7'});
    app.close();
    final (_, again, _, _) = await carried(null, device); panel(again).put('loan', 'l-7'); button(again); await soon(); await soon();
    expect(panel(again).signed, {'slip': 'Emma is back'});
  });
  test('what another device handed over goes to this one, and never to a component', () async {
    final (app, home, device, _) = await carried(); final went = <Place>[]; app.onGo = went.add;
    expect(panel(home).takes('30001000034427'), isFalse);
    expect((await button(home, 2).press({'find': '  APPD1:THEIRS'})).isDone, isTrue);
    expect([device.read, went, device.all.where((it) => it.to.path.endsWith('/books'))], [['APPD1:THEIRS'], [Place('handed/7')], isEmpty]);
    expect((await button(home, 2).press({'note': 'APPD1:OTHER'})).isDone, isTrue, reason: 'under a name that the component did not ask for');
    expect([device.read, device.all.where((it) => it.to.path.endsWith('/books'))], [['APPD1:THEIRS', 'APPD1:OTHER'], isEmpty]);
  });
  test('the sentence is asked of this device alone, and is there when it is known', () async {
    final (_, home, device, _) = await carried(); var drawn = 0; home.listen(() => drawn++);
    expect(panel(home).handed('7').agrees, isNull); await soon(); await soon();
    expect([panel(home).handed('7').agrees, drawn], [sentence, 1]);
    device.did = 'APPD1:DONE'; await home.refresh(); await soon(); await soon();
    expect(panel(home).handed('7').slip, 'APPD1:DONE');
  });
}
