// What the operators of the two applications say: which of mission control's components may look at
// what there, and steer what. `appd steerers hartwell` lists it, `appd shut-out` ends it.
import { appd } from "../host.mjs";

/** `mission`, `shop`, `center`: what the three are called here. Only those that are named are asked. */
export function letIn({ mission, shop, center }) {
  const may = (app, name, component, ...what) => app && appd(["let-in", app, name, "--component", `${mission}/main/${component}`, ...what]);
  may(shop, "mission-control", "hartwell", "--look", "ecommerce/*,store-001/*", "--nodes", "store-001");
  may(shop, "shipping-team", "no-rush-first", "--steer", "ecommerce/shipping");
  may(shop, "pickup-team", "say-when-ready", "--steer", "store-001/store-pickup");
  // Whoever is on call for the checkout may take back what is beneath it, whoever's it is.
  for (const promise of ["checkout-in-time", "orders-go-through"]) may(shop, promise, promise, "--steer", "ecommerce/shipping,store-001/store-pickup");
  may(center, "mission-control", "distribution", "--look", "reno/*,columbus/*", "--nodes", "reno,columbus");
}
