// A component in AssemblyScript.
@external("appd", "input_len") declare function input_len(): u32;
@external("appd", "input_read") declare function input_read(at: usize): void;
@external("appd", "output") declare function output(at: usize, len: u32): void;
@external("appd", "call") declare function call(at: usize, len: u32): u32;
@external("appd", "result_read") declare function result_read(at: usize): void;

function ask(question: string): string {
  const q = String.UTF8.encode(question);
  const said = new ArrayBuffer(call(changetype<usize>(q), q.byteLength));
  result_read(changetype<usize>(said));
  return String.UTF8.decode(said);
}
function field(json: string, name: string): string {
  let at = json.indexOf('"' + name + '":');
  if (at < 0) return "null";
  at += name.length + 3;
  let end = at;
  if (json.charAt(at) == '"') {
    for (end++; json.charAt(end) != '"'; end++) if (json.charAt(end) == "\\") end++;
    end++;
  } else while (!",}]".includes(json.charAt(end))) end++;
  return json.substring(at, end);
}
function handle(input: string): string {
  const entrypoint = field(input, "entrypoint"), id = field(input, "id");
  if (field(input, "kind") == '"entity"') {
    const had = field(ask('{"op":"state.get","key":"n"}'), "ok");
    let count = had == "null" ? 0 : I32.parseInt(had);
    if (field(input, "method") == '"add"') ask('{"op":"state.put","key":"n","value":' + (++count).toString() + "}");
    return '{"ok":' + count.toString() + "}";
  }
  if (entrypoint != '"Add"' && entrypoint != '"Get"') return '{"error":{"message":"no such entrypoint","status":404}}';
  const method = entrypoint == '"Add"' ? "add" : "get";
  const count = field(ask('{"op":"entity","kind":"tally","id":' + id + ',"method":"' + method + '","args":[]}'), "ok");
  const now = field(ask('{"op":"now"}'), "ok"), dice = I32.parseInt(field(ask('{"op":"uuid"}'), "ok").substr(1, 4), 16) % 6 + 1;
  return '{"ok":{"status":' + (method == "add" ? "201" : "200") + ',"body":{"language":"assemblyscript","id":' + id + ',"count":' + count + ',"at":' + now + ',"dice":' + dice.toString() + "}}}";
}
export function appd_handle(): void {
  const bytes = new ArrayBuffer(input_len());
  input_read(changetype<usize>(bytes));
  const out = String.UTF8.encode(handle(String.UTF8.decode(bytes)));
  output(changetype<usize>(out), out.byteLength);
}
