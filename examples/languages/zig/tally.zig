// A component in Zig: no system at all, only the host.
const std = @import("std");

extern "appd" fn input_len() u32;
extern "appd" fn input_read(at: [*]u8) void;
extern "appd" fn output(at: [*]const u8, len: u32) void;
extern "appd" fn call(at: [*]const u8, len: u32) u32;
extern "appd" fn result_read(at: [*]u8) void;

const Json = std.json.Value;
const Error = error{Failed} || std.mem.Allocator.Error;

fn ask(all: std.mem.Allocator, question: anytype) Error!Json {
    const q = try std.json.Stringify.valueAlloc(all, question, .{});
    const said = try all.alloc(u8, call(q.ptr, @intCast(q.len)));
    result_read(said.ptr);
    const answer = std.json.parseFromSliceLeaky(Json, all, said, .{}) catch return error.Failed;
    return answer.object.get("ok") orelse error.Failed;
}
fn handle(all: std.mem.Allocator, in: Json) ![]u8 {
    const r = in.object;
    const method = r.get("method").?.string;
    if (std.mem.eql(u8, r.get("kind").?.string, "entity")) {
        var n: i64 = switch (try ask(all, .{ .op = "state.get", .key = "n" })) {
            .integer => |had| had,
            else => 0,
        };
        if (std.mem.eql(u8, method, "add")) {
            n += 1;
            _ = try ask(all, .{ .op = "state.put", .key = "n", .value = n });
        }
        return std.json.Stringify.valueAlloc(all, .{ .ok = n }, .{});
    }
    const entrypoint = r.get("entrypoint").?.string;
    const add = std.mem.eql(u8, entrypoint, "Add");
    if (!add and !std.mem.eql(u8, entrypoint, "Get"))
        return std.json.Stringify.valueAlloc(all, .{ .@"error" = .{ .message = "no such entrypoint", .status = 404 } }, .{});
    const id = r.get("args").?.array.items[0].object.get("params").?.object.get("id").?.string;
    const count = try ask(all, .{ .op = "entity", .kind = "tally", .id = id, .method = if (add) "add" else "get", .args = [0]u8{} });
    const now = try ask(all, .{ .op = "now" });
    const some = try ask(all, .{ .op = "uuid" });
    var random = std.Random.DefaultPrng.init(std.hash.Wyhash.hash(0, some.string));
    _ = try ask(all, .{ .op = "log", .message = id });
    return std.json.Stringify.valueAlloc(all, .{ .ok = .{
        .status = @as(u16, if (add) 201 else 200),
        .body = .{ .language = "zig", .id = id, .count = count, .at = now, .dice = random.random().intRangeAtMost(u8, 1, 6) },
    } }, .{});
}
export fn appd_handle() void {
    var arena = std.heap.ArenaAllocator.init(std.heap.wasm_allocator);
    defer arena.deinit();
    const all = arena.allocator();
    const in = all.alloc(u8, input_len()) catch return;
    input_read(in.ptr);
    const request = std.json.parseFromSliceLeaky(Json, all, in, .{}) catch return;
    const out = handle(all, request) catch "{\"error\":{\"message\":\"it failed\"}}";
    output(out.ptr, @intCast(out.len));
}
