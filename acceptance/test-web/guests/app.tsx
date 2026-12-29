import { scene } from "@nimbusxr/appd-pieces/scene";
import { start } from "@nimbusxr/appd-react";
import "@nimbusxr/appd-react/style.css";

// What is in sight on the page now says so (`data-seen`): only the browser knows, and a scenario asks it.
const seen = new IntersectionObserver((all) => { for (const { target, isIntersecting } of all) target.setAttribute("data-seen", isIntersecting ? "yes" : "no"); });
new MutationObserver(() => { for (const one of document.querySelectorAll(".panel *")) seen.observe(one); }).observe(document.body, { childList: true, subtree: true });
// All that an app hands to the starter: a piece, and a way to ask for the owner of the device. This one answers "yes" where that is what it is to ask for.
start({ pieces: { scene }, owner: () => async (reason) => (reason === "yes" ? "yes" : "no") });
