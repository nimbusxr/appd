package appd.events;

import java.io.IOException;

/** Something in the bucket does not look as this knows it. To go on would be to leave something out: the connector stops, and says so. */
final class UnknownForm extends IOException {
    UnknownForm(String what) {
        super(what + ". This was made for the files of workerd 1.20261223.1: is a newer one writing them?");
    }
}
