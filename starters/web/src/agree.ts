// The question before this device signs something for the person: `app.agree = agree({ yes: "I agree", no: "Not now" })`.
//
// It is a dialog of the page's own over everything else on it: nothing beside it can be reached while it is there, and what a component draws opens
// under it or later (sdk/web/blocks). The sentence is written as text, whatever is in it, and has the focus: a screen reader reads it, and with a
// keyboard the first button after it is the no, as Escape is. Neither can be pressed for half a second: whoever presses twice where
// a button was has not read anything, and has not said no either. Its two words are the app's, and so is how it looks: it is
// `<dialog class="appd-agree">`, with a `p` and two `button`s, of which the second says yes.
const HOLD = 500;

export function agree(words: { yes: string; no: string }): (sentence: string) => Promise<boolean> {
  return (sentence) => new Promise((says) => {
    const box = document.createElement("dialog"), said = document.createElement("p"), answers = document.createElement("div"), no = document.createElement("button"), yes = document.createElement("button");
    box.className = "appd-agree"; said.id = `appd-agree-${Date.now()}`; said.textContent = sentence; said.tabIndex = -1; said.autofocus = true;
    no.type = yes.type = "button"; no.textContent = words.no; yes.textContent = words.yes;
    box.setAttribute("role", "alertdialog"); box.setAttribute("aria-labelledby", said.id);
    answers.append(no, yes); box.append(said, answers);
    no.disabled = yes.disabled = true;
    const soon = setTimeout(() => { no.disabled = yes.disabled = false; }, HOLD), over = (answer: boolean): void => { clearTimeout(soon); box.close(); box.remove(); says(answer); };
    yes.onclick = (e) => { if (e.isTrusted) over(true); };
    no.onclick = () => over(false);
    // (By Escape, or by the device's way back.)
    box.oncancel = (e) => { e.preventDefault(); over(false); };
    document.body.append(box); box.showModal();
  });
}
