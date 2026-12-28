package appd.events;

import java.io.IOException;
import java.nio.ByteBuffer;
import java.nio.channels.FileChannel;
import java.nio.charset.StandardCharsets;
import java.util.function.Predicate;

/**
 * A table in a SQLite file, read as the format of that file is written down (sqlite.org/fileformat2.html). Of all that is in the file only
 * the pages of this one table are looked at.
 */
final class Table {
    private final FileChannel file;
    private final int size, usable, root;

    /** Null where the file has no such table. */
    static Table of(FileChannel file, String name) throws IOException {
        ByteBuffer head = ByteBuffer.allocate(100);
        if (file.read(head, 0) < 100) return null;
        int size = head.getShort(16) == 1 ? 65536 : Short.toUnsignedInt(head.getShort(16)), usable = size - Byte.toUnsignedInt(head.get(20));
        if (head.getInt(56) != 1) throw new UnknownForm("the text of this database is not UTF-8");
        // The first page lists them: type, name, the table it belongs to, where it begins, how it was made.
        long[] root = {0};
        new Table(file, size, usable, 1).rows(0, row -> {
            if (!row.text(0).equals("table") || !row.text(1).equals(name)) return true;
            root[0] = row.number(3);
            return false;
        });
        return root[0] == 0 ? null : new Table(file, size, usable, (int) root[0]);
    }

    private Table(FileChannel file, int size, int usable, int root) {
        this.file = file;
        this.size = size;
        this.usable = usable;
        this.root = root;
    }

    /** All rows after that one, in their order, for as long as whoever takes them wants more. */
    boolean rows(long after, Predicate<Row> takes) throws IOException {
        return rows(root, after, takes);
    }

    private boolean rows(int number, long after, Predicate<Row> takes) throws IOException {
        ByteBuffer page = page(number);
        int head = number == 1 ? 100 : 0, kind = page.get(head), cells = Short.toUnsignedInt(page.getShort(head + 3));
        if (kind != 5 && kind != 13) throw new UnknownForm("page " + number + " is no page of a table");
        for (int i = 0; i < cells; i++) {
            page.position(Short.toUnsignedInt(page.getShort(head + (kind == 5 ? 12 : 8) + i * 2)));
            if (kind == 5) {
                // Another page, and the last row that is in it.
                int child = page.getInt();
                if (varint(page) > after && !rows(child, after, takes)) return false;
            } else {
                int bytes = (int) varint(page);
                long n = varint(page);
                if (n > after && !takes.test(new Row(n, whole(page, bytes)))) return false;
            }
        }
        return kind != 5 || rows(page.getInt(head + 8), after, takes);
    }

    private ByteBuffer page(int number) throws IOException {
        ByteBuffer page = ByteBuffer.allocate(size);
        if (file.read(page, (long) (number - 1) * size) < size) throw new UnknownForm("page " + number + " is not there");
        return page.position(0);
    }

    /** What is in a row. Of a long one, the rest is in pages of its own, each of which names the next. */
    private ByteBuffer whole(ByteBuffer page, int bytes) throws IOException {
        int least = (usable - 12) * 32 / 255 - 23, here = bytes;
        if (bytes > usable - 35) {
            here = least + (bytes - least) % (usable - 4);
            if (here > usable - 35) here = least;
        }
        ByteBuffer all = ByteBuffer.allocate(bytes);
        all.put(page.slice(page.position(), here));
        if (here < bytes) {
            for (int next = page.getInt(page.position() + here); next != 0 && all.hasRemaining(); ) {
                ByteBuffer more = page(next);
                next = more.getInt();
                all.put(more.slice(4, Math.min(usable - 4, all.remaining())));
            }
        }
        if (all.hasRemaining()) throw new UnknownForm("a row is not whole");
        return all.flip();
    }

    /** A number of one to nine bytes. */
    private static long varint(ByteBuffer from) {
        long n = 0;
        for (int i = 0; i < 8; i++) {
            byte b = from.get();
            n = n << 7 | b & 0x7f;
            if (b >= 0) return n;
        }
        return n << 8 | Byte.toUnsignedLong(from.get());
    }

    /** A row: its number, and first of what kind and how long each of its values is, then the values. */
    record Row(long n, ByteBuffer data) {
        private ByteBuffer value(int column, long[] kind) {
            ByteBuffer kinds = data.duplicate().position(0);
            int at = (int) varint(kinds), end = at;
            for (int i = 0; kinds.position() < end; i++) {
                long k = varint(kinds);
                int bytes = k >= 12 ? (int) ((k - 12) / 2) : new int[] {0, 1, 2, 3, 4, 6, 8, 8, 0, 0, 0, 0}[(int) k];
                kind[0] = k;
                if (i == column) return data.slice(at, bytes);
                at += bytes;
            }
            kind[0] = 0;
            return ByteBuffer.allocate(0);
        }

        String text(int column) {
            return StandardCharsets.UTF_8.decode(value(column, new long[1])).toString();
        }

        long number(int column) {
            long[] kind = {0};
            ByteBuffer value = value(column, kind);
            if (kind[0] == 8 || kind[0] == 9) return kind[0] - 8;
            long n = value.hasRemaining() ? value.get() : 0;
            while (value.hasRemaining()) n = n << 8 | Byte.toUnsignedLong(value.get());
            return n;
        }
    }
}
