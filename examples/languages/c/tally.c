// A component in C, with the standard library it was built with.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include <unistd.h>

#define APPD(name) __attribute__((import_module("appd"), import_name(#name))) extern
APPD(input_len) unsigned input_len(void);
APPD(input_read) void input_read(char *at);
APPD(output) void output(const char *at, unsigned len);
APPD(call) unsigned call(const char *at, unsigned len);
APPD(result_read) void result_read(char *at);

// What follows "name": in some JSON, up to where it ends: enough for what this reads.
static char *field(const char *json, const char *name) {
  char key[32];
  snprintf(key, sizeof key, "\"%s\":", name);
  const char *at = strstr(json, key);
  if (!at) return strdup("null");
  at += strlen(key);
  const char *end = at;
  if (*at == '"') {
    for (end++; *end != '"'; end++) if (*end == '\\') end++;
    end++;
  } else end += strcspn(at, ",}]");
  return strndup(at, end - at);
}
static char *ask(const char *question) {
  unsigned n = call(question, strlen(question));
  char *said = calloc(n + 1, 1);
  result_read(said);
  return said;
}
static void answer(const char *json) { output(json, strlen(json)); }

__attribute__((export_name("appd_handle"))) void appd_handle(void) {
  unsigned n = input_len();
  char *in = calloc(n + 1, 1), *text = NULL;
  input_read(in);
  char *kind = field(in, "kind"), *entrypoint = field(in, "entrypoint"), *id = field(in, "id"), *method = field(in, "method");
  if (!strcmp(kind, "\"entity\"")) {
    char *had = ask("{\"op\":\"state.get\",\"key\":\"n\"}");
    int count = atoi(field(had, "ok"));
    if (!strcmp(method, "\"add\"")) {
      asprintf(&text, "{\"op\":\"state.put\",\"key\":\"n\",\"value\":%d}", ++count);
      ask(text);
    }
    asprintf(&text, "{\"ok\":%d}", count);
  } else if (!strcmp(entrypoint, "\"Add\"") || !strcmp(entrypoint, "\"Get\"")) {
    int add = entrypoint[1] == 'A';
    asprintf(&text, "{\"op\":\"entity\",\"kind\":\"tally\",\"id\":%s,\"method\":\"%s\",\"args\":[]}", id, add ? "add" : "get");
    char *count = field(ask(text), "ok");
    struct timespec now;
    clock_gettime(CLOCK_REALTIME, &now);
    unsigned dice;
    getentropy(&dice, sizeof dice);
    printf("%s %s\n", add ? "add" : "get", id);
    fflush(stdout);
    asprintf(&text, "{\"ok\":{\"status\":%d,\"body\":{\"language\":\"c\",\"id\":%s,\"count\":%s,\"at\":%lld,\"dice\":%u}}}", add ? 201 : 200, id, count, now.tv_sec * 1000LL + now.tv_nsec / 1000000, dice % 6 + 1);
  } else asprintf(&text, "{\"error\":{\"message\":\"no such entrypoint\",\"status\":404}}");
  answer(text);
}
