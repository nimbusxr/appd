import { scene } from "@nimbusxr/appd-pieces/scene";
import { start } from "@nimbusxr/appd-react";
import "@nimbusxr/appd-react/style.css";

// All that an app hands to the starter: a piece, and a way to ask for the owner of the device. This one answers "yes" where that is what it is to ask for.
start({ pieces: { scene }, owner: () => async (reason) => (reason === "yes" ? "yes" : "no") });
