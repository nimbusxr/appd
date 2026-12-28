// What a link may say, and where it leads: dart test, in sdk/dart.
import 'dart:convert';

import 'package:appd/appd.dart';
import 'package:test/test.dart';

import 'made.dart';

const desk = 'https://library.example/app/main/desk';
FromLink link(String said, {bool development = false}) => FromLink(Uri.parse(said), development: development);

void main() {
  test('a link leads to a screen of what the app shows, and nowhere else', () async {
    final (app, _, _) = await opened();
    Place? to(String said) { app.hush(Told.values.toSet()); return app.follow(link(said)); }
    for (final said in ['appd-library://open?at=$desk/book/42', 'appd-library://open?at=${Uri.encodeQueryComponent('$desk/book/42')}', '$desk/book/42']) { expect(to(said), Place('book/42'), reason: said); expect(app.view.notice, null); }
    expect(to('appd-library://open?at=$desk'), app.home);
    for (final said in ['https://elsewhere.example/app/main/desk/book/42', 'http://library.example/app/main/desk', 'https://library.example/other/main/desk', 'https://library.example/app/main/desk/../../../other', 'book/42', 'file:///app/main/desk', '', '%']) {
      expect(to('appd-library://open?at=$said'), null, reason: said); expect(app.view.notice?.what, Told.notAnAddress);
    }
    expect(to('appd-library://open'), null); expect(to('appd-library:'), null);
  });
  test('only in an app that is being developed does one say more', () async {
    const said = 'appd-library://open?at=https://elsewhere.example/app/main/desk/book/42&session=of-Ada&edge=8791&scopes=north&node=desk-1&peers=http://10.0.0.2/_mesh/desk-2';
    for (final it in [link(said), link('$said&as=released', development: true), link('$desk?session=of-Ada', development: true)]) {
      final device = Made(); await it.keep(device);
      expect((it.opens, it.session, device.kept.length), (false, null, 0));
    }
    final it = link(said, development: true); expect((it.opens, it.leads, it.session), (true, true, 'of-Ada'));
    for (final said in ['', 'nowhere', 'https://library.example/app/main', 'https://library.example/@desk-1/app/main', 'ftp://library.example/app/main/desk']) { expect(link('appd-library://open?at=$said', development: true).leads, isFalse, reason: said); }
  });
  test('a device remembers what it is to its operator, and a script says where its node listens', () async {
    final device = Made(), said = link('appd-library://open?at=$desk&edge=8791&scopes=north,main&peers=http://10.0.0.2/_mesh/desk-2', development: true); await said.keep(device);
    Future<(Node?, Map)> starts(String at, {bool development = true}) async { late Map all; final node = await Node.start((config) async { all = jsonDecode(config); return 49152; }, at, device: device, folder: '/f', development: development); return (node, all); }
    final (node, all) = await starts('$desk/book/42');
    expect((node!.name, node.origin), ('app-library-example-enrolled', 'http://127.0.0.1:49152'));
    expect([all['scopes'], all['peers'], all['port'], all['anyone']], ['north,main', 'http://10.0.0.2/_mesh/desk-2', 8791, true]);
    final (_, released) = await starts(desk, development: false); expect([released['scopes'], released.containsKey('port'), released.containsKey('anyone')], ['north,main', false, false]);
    final (other, none) = await starts('https://library.example/app/north/desk'); expect((other!.name, none.containsKey('scopes')), ('app-library-example', false));
  });
  test('opened at a screen, the application begins there', () async {
    final app = AppdApp('$desk/book/42', device: Made()); addTearDown(app.close);
    expect((app.start, app.home), (Place('book/42'), Place('')));
  });
}
