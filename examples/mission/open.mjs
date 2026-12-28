#!/usr/bin/env node
// Mission control, on a running host (`mise run serve`) where Hartwell (`mise run shop`) and
// Distribution (`mise run distribution`) are open: composes it, lets it in at both, and says
// where to open it and how to give it something to see.
//
//   node examples/mission/open.mjs
import { DEFAULT_URL, appd, open, told } from "../host.mjs";
import { letIn } from "./let-in.mjs";

for (const [app, task] of [["hartwell", "shop"], ["distribution", "distribution"]]) {
  if (!told(["status", app]).generation) throw new Error(`${app} is not open: mise run ${task}`);
}
open("examples/mission/compositions/mission.yaml", "mission");
// What the shop is asked with by a carrier, for whoever tries that (below).
appd(["secret", "shipping/carrier-key", "carrier_test_hartwell"]);
letIn({ mission: "mission", shop: "hartwell", center: "distribution" });

const tool = "framework/cli/appd", at = `${DEFAULT_URL}/mission/main/office`;
console.log(`Mission control is open: ${at}

  badge 1001, PIN 1001   Amara, a leader
  badge 2002, PIN 2002   Noor, of the Shipping team
  badge 3003, PIN 3003   Teo, on call for Checkout

Something to try, for a quarter of the people: no-rush delivery first. And at the store: saying when it is ready.
  ${tool} variant hartwell ecommerce shipping next shipping@1.0.0 --percent 25 --config '{"cost":0,"days":7,"label":"No-rush delivery, within a week"}'
  ${tool} variant hartwell store-001 store-pickup next store-pickup@1.0.0 --percent 50 --config '{"name":"Hartwell Mission Street","note":"Ready within the hour"}'
  node examples/mission/shoppers.mjs --people 300 --until-the-door     (they pay by card: mise run provider)

The week before the holidays many are in a hurry, and too many leave. The trial ends itself, within a minute:
  node examples/mission/shoppers.mjs --people 200 --hurry 90

And a version of shipping that books every parcel with a carrier, for a quarter of the people. The carrier
is slow, so for them the checkout is too. Nothing fails. Teo has something to do:
  ${tool} variant hartwell ecommerce shipping carrier shipping@1.0.0 --percent 25 --config '{"cost":500,"outside":{"carrier":{"url":"http://provider.localhost:8789/slow/v1","key":{"$secret":"shipping/carrier-key"}}}}'
  node examples/mission/shoppers.mjs --people 100

A building that loses its line (three servers each in Reno and Columbus, in containers; and mise run server):
  node examples/mission/machines.mjs
  node examples/mission/machines.mjs columbus --off     (and --on)`);
