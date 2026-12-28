// A component in C++: the standard library, its streams and its containers.
#include <chrono>
#include <iostream>
#include <map>
#include <random>
#include <sstream>
#include <string>
#include <vector>

#define APPD(name) __attribute__((import_module("appd"), import_name(#name)))
extern "C" {
APPD(input_len) unsigned input_len();
APPD(input_read) void input_read(char *at);
APPD(output) void output(const char *at, unsigned len);
APPD(call) unsigned call(const char *at, unsigned len);
APPD(result_read) void result_read(char *at);
}

static std::string field(const std::string &json, const std::string &name) {
  auto at = json.find("\"" + name + "\":");
  if (at == std::string::npos) return "null";
  at += name.size() + 3;
  auto end = at;
  if (json[at] == '"') {
    for (end++; json[end] != '"'; end++) if (json[end] == '\\') end++;
    end++;
  } else end = json.find_first_of(",}]", at);
  return json.substr(at, end - at);
}
static std::string ask(const std::string &question) {
  std::string said(call(question.data(), question.size()), '\0');
  result_read(said.data());
  return said;
}
static std::string handle(const std::string &in) {
  auto entrypoint = field(in, "entrypoint"), id = field(in, "id");
  std::ostringstream out;
  if (field(in, "kind") == "\"entity\"") {
    auto had = field(ask(R"({"op":"state.get","key":"n"})"), "ok");
    int count = had == "null" ? 0 : std::stoi(had);
    if (field(in, "method") == "\"add\"") ask(R"({"op":"state.put","key":"n","value":)" + std::to_string(++count) + "}");
    out << R"({"ok":)" << count << "}";
    return out.str();
  }
  static const std::map<std::string, std::pair<std::string, int>> routes = {{"\"Add\"", {"add", 201}}, {"\"Get\"", {"get", 200}}};
  auto route = routes.find(entrypoint);
  if (route == routes.end()) return R"({"error":{"message":"no such entrypoint","status":404}})";
  auto [method, status] = route->second;
  auto count = field(ask(R"({"op":"entity","kind":"tally","id":)" + id + R"(,"method":")" + method + R"(","args":[]})"), "ok");
  auto now = std::chrono::duration_cast<std::chrono::milliseconds>(std::chrono::system_clock::now().time_since_epoch()).count();
  std::uniform_int_distribution<int> dice(1, 6);
  std::random_device random;
  std::cout << method << " " << id << std::endl;
  out << R"({"ok":{"status":)" << status << R"(,"body":{"language":"cpp","id":)" << id << R"(,"count":)" << count << R"(,"at":)" << now << R"(,"dice":)" << dice(random) << "}}}";
  return out.str();
}
extern "C" __attribute__((export_name("appd_handle"))) void appd_handle() {
  std::string in(input_len(), '\0');
  input_read(in.data());
  auto out = handle(in);
  output(out.data(), out.size());
}
