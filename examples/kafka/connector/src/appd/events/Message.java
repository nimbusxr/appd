package appd.events;

import java.io.IOException;
import java.io.InputStream;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.List;

/** Cap'n Proto, as far as workerd's log needs it: a message, and the structs in it (capnproto.org/encoding.html). */
record Message(Struct root, int end) {

    /** The message that begins there. `end`: where the next one does. */
    static Message at(ByteBuffer from, int start) {
        ByteBuffer all = from.duplicate().order(ByteOrder.LITTLE_ENDIAN);
        int count = all.getInt(start) + 1, at = start + ((4 + 4 * count + 7) & ~7);
        ByteBuffer[] segments = new ByteBuffer[count];
        for (int i = 0; i < count; i++) {
            int size = all.getInt(start + 4 + 4 * i) * 8;
            segments[i] = all.slice(at, size).order(ByteOrder.LITTLE_ENDIAN);
            at += size;
        }
        return new Message(Pointer.at(segments, 0, 0).struct(), at);
    }

    /** The one that a file begins with. What comes after it is still to be read. */
    static Message first(InputStream from) throws IOException {
        ByteBuffer count = ByteBuffer.wrap(from.readNBytes(4)).order(ByteOrder.LITTLE_ENDIAN);
        int segments = count.getInt() + 1;
        ByteBuffer sizes = ByteBuffer.wrap(from.readNBytes(4 * segments + (segments % 2 == 0 ? 4 : 0))).order(ByteOrder.LITTLE_ENDIAN);
        int size = 0;
        for (int i = 0; i < segments; i++) size += sizes.getInt(i * 4) * 8;
        ByteBuffer all = ByteBuffer.allocate(4 + sizes.capacity() + size);
        all.put(count.rewind()).put(sizes).put(from.readNBytes(size));
        return at(all, 0);
    }

    /** `at`: where that is which it points at. `low` and `high`: the two halves of the pointer itself. */
    private record Pointer(ByteBuffer[] segments, int segment, int at, int low, int high) {
        static Pointer at(ByteBuffer[] segments, int segment, int at) {
            int low = segments[segment].getInt(at), high = segments[segment].getInt(at + 4);
            if ((low & 3) != 2) return new Pointer(segments, segment, at + 8 + (low >> 2) * 8, low, high);
            // It is in another segment. Where there was no room for it there, two words say where it is, and what.
            int pad = (low >>> 3) * 8;
            if ((low & 4) == 0) return at(segments, high, pad);
            ByteBuffer there = segments[high];
            return new Pointer(segments, there.getInt(pad + 4), (there.getInt(pad) >>> 3) * 8, there.getInt(pad + 8), there.getInt(pad + 12));
        }

        boolean none() {
            return low == 0 && high == 0;
        }

        Struct struct() {
            return new Struct(segments, segment, at, none() ? 0 : high & 0xffff, none() ? 0 : high >>> 16);
        }
    }

    /** `words` of numbers, and after them `pointers`. What a newer writer has added is not looked at, and what an older one left out is 0. */
    record Struct(ByteBuffer[] segments, int segment, int at, int words, int pointers) {
        int u16(int n) {
            return n * 2 < words * 8 ? Short.toUnsignedInt(segments[segment].getShort(at + n * 2)) : 0;
        }

        long u32(int n) {
            return n * 4 < words * 8 ? Integer.toUnsignedLong(segments[segment].getInt(at + n * 4)) : 0;
        }

        long u64(int n) {
            return n * 8 < words * 8 ? segments[segment].getLong(at + n * 8) : 0;
        }

        private Pointer pointer(int n) {
            return n < pointers ? Pointer.at(segments, segment, at + words * 8 + n * 8) : new Pointer(segments, segment, at, 0, 0);
        }

        ByteBuffer data(int n) {
            Pointer to = pointer(n);
            return to.none() ? ByteBuffer.allocate(0) : segments[to.segment].slice(to.at, to.high >>> 3);
        }

        /** (Text ends with a zero.) */
        String text(int n) {
            ByteBuffer data = data(n);
            return StandardCharsets.UTF_8.decode(data.slice(0, Math.max(0, data.remaining() - 1))).toString();
        }

        Struct struct(int n) {
            return pointer(n).struct();
        }

        /** A list of structs: its first word says how many there are, and how large each is. */
        List<Struct> list(int n) {
            Pointer to = pointer(n);
            List<Struct> all = new ArrayList<>();
            if (to.none()) return all;
            int count = segments[to.segment].getInt(to.at) >>> 2, shape = segments[to.segment].getInt(to.at + 4), words = shape & 0xffff, pointers = shape >>> 16;
            for (int i = 0; i < count; i++) all.add(new Struct(segments, to.segment, to.at + 8 + i * (words + pointers) * 8, words, pointers));
            return all;
        }
    }
}
