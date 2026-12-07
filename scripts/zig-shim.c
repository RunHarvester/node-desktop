// Forwards to `zig <SUB> [<PRE>] args...`: cc-rs runs one executable, not a command line with a space in it.
// Built by scripts/build-cli-targets.ps1: zcc.exe (SUB=cc) and llvm-lib.exe (SUB=lib).
#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#ifndef SUB
#error SUB
#endif
#ifndef PRE
#define PRE ""
#endif

static void quote(char **buf, size_t *len, size_t *cap, const char *a) {
    size_t need = strlen(a) * 2 + 4;
    while (*len + need >= *cap) { *cap *= 2; *buf = realloc(*buf, *cap); }
    char *p = *buf + *len;
    *p++ = '"';
    for (const char *s = a;; s++) {
        size_t bs = 0;
        while (*s == '\\') { bs++; s++; }
        if (*s == 0) { for (size_t i = 0; i < bs * 2; i++) *p++ = '\\'; break; }
        if (*s == '"') { for (size_t i = 0; i < bs * 2 + 1; i++) *p++ = '\\'; *p++ = '"'; }
        else { for (size_t i = 0; i < bs; i++) *p++ = '\\'; *p++ = *s; }
    }
    *p++ = '"'; *p++ = ' ';
    *len = (size_t)(p - *buf);
}

int main(int argc, char **argv) {
    size_t cap = 4096, len = 0;
    char *buf = malloc(cap);
    quote(&buf, &len, &cap, "zig");
    quote(&buf, &len, &cap, SUB);
    if (PRE[0]) {
        char pre[] = PRE;
        for (char *t = strtok(pre, " "); t; t = strtok(NULL, " ")) quote(&buf, &len, &cap, t);
    }
    for (int i = 1; i < argc; i++) quote(&buf, &len, &cap, argv[i]);
    buf[len] = 0;
    STARTUPINFOA si = { sizeof si };
    PROCESS_INFORMATION pi;
    if (!CreateProcessA(NULL, buf, NULL, NULL, TRUE, 0, NULL, NULL, &si, &pi)) { fprintf(stderr, "shim: cannot run zig\n"); return 127; }
    WaitForSingleObject(pi.hProcess, INFINITE);
    DWORD code = 1;
    GetExitCodeProcess(pi.hProcess, &code);
    return (int)code;
}
