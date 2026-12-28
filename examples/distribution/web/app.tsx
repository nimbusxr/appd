// The page of this application in a browser: the same one at every address. What is on it, and
// where, its appd components say.
import { icons, start } from "@nimbusxr/appd-react";
import "@nimbusxr/appd-react/style.css";

start({
  icons: {
    ...icons, list: "M9 6h11M9 12h11M9 18h11M4 6h.01M4 12h.01M4 18h.01", stop: "M8.500 3h7L21 8.500v7L15.500 21h-7L3 15.500v-7zM12 8v5M12 16h.01",
    truck: "M3 6h11v10H3zM14 9h4l3 3v4h-7M7 19a2 2 0 100-4 2 2 0 000 4zM17 19a2 2 0 100-4 2 2 0 000 4z",
  },
});
