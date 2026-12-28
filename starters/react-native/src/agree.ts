// The question before this device signs something for the person: `app.agree = agree({ yes: "I agree", no: "Not now" })`.
//
// It is the phone's own, in a window over everything that the app shows, and it says nothing but the sentence. Whoever taps twice where a button was has
// not read anything: what is tapped within half a second is no answer, and it asks again. The way back of an Android phone is a no.
import { Alert } from "react-native";

const HOLD = 500;

export const agree = (words: { yes: string; no: string }) => (sentence: string): Promise<boolean> => new Promise((says) => {
  const asks = (): void => {
    const since = Date.now(), answer = (is: boolean) => (): void => (Date.now() - since < HOLD ? asks() : says(is));
    Alert.alert("", sentence, [{ text: words.no, style: "cancel", onPress: answer(false) }, { text: words.yes, onPress: answer(true) }], { cancelable: true, onDismiss: () => says(false) });
  };
  asks();
});
