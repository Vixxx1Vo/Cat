#define _POSIX_C_SOURCE 200809L
/* Cat C99 port: animation is loaded from RES/TEXT, never compiled into this file. */
#include <stdio.h>
#include <string.h>
#include <time.h>
#ifdef _WIN32
#include <conio.h>
#include <windows.h>
#else
#include <sys/select.h>
#include <sys/ioctl.h>
#include <termios.h>
#include <unistd.h>
static struct termios saved_termios;
static int raw_enabled;
static void terminal_raw(int enable) {
    if (enable && !raw_enabled && tcgetattr(STDIN_FILENO, &saved_termios) == 0) {
        struct termios raw = saved_termios;
        raw.c_lflag &= (tcflag_t) ~(ICANON | ECHO);
        raw.c_cc[VMIN] = 0; raw.c_cc[VTIME] = 0;
        tcsetattr(STDIN_FILENO, TCSANOW, &raw); raw_enabled = 1;
    } else if (!enable && raw_enabled) {
        tcsetattr(STDIN_FILENO, TCSANOW, &saved_termios); raw_enabled = 0;
    }
}
#endif

#define FRAME_MS 100
#define LINE_CAP 128
#define SEP "---FRAME---"

static void pause_ms(unsigned n) {
#ifdef _WIN32
    Sleep(n);
#else
    struct timespec t = {(time_t)(n / 1000), (long)(n % 1000) * 1000000L};
    nanosleep(&t, 0);
#endif
}
static int key_ready(void) {
#ifdef _WIN32
    return _kbhit();
#else
    fd_set fds; struct timeval tv = {0, 0};
    FD_ZERO(&fds); FD_SET(STDIN_FILENO, &fds);
    return select(STDIN_FILENO + 1, &fds, 0, 0, &tv) > 0;
#endif
}
static int read_key(void) {
#ifdef _WIN32
    return _getch();
#else
    unsigned char c; return read(STDIN_FILENO, &c, 1) == 1 ? c : -1;
#endif
}
static unsigned term_size(int columns) {
#ifdef _WIN32
    CONSOLE_SCREEN_BUFFER_INFO i;
    if (GetConsoleScreenBufferInfo(GetStdHandle(STD_OUTPUT_HANDLE), &i))
        return columns ? (unsigned)(i.srWindow.Right-i.srWindow.Left+1) : (unsigned)(i.srWindow.Bottom-i.srWindow.Top+1);
#else
    struct winsize w;
    if (ioctl(STDOUT_FILENO, TIOCGWINSZ, &w) == 0) {
        unsigned n = columns ? w.ws_col : w.ws_row; if (n) return n;
    }
#endif
    return columns ? 80u : 24u;
}
static void clear_screen(void) { fputs("\033[H\033[2J", stdout); }
static int show_frame(FILE *f) {
    char line[LINE_CAP]; unsigned row=0, cols=term_size(1), rows=term_size(0);
    int got=0; clear_screen();
    while (fgets(line, sizeof line, f)) {
        size_t n=strlen(line);
        while(n && (line[n-1]=='\\n' || line[n-1]=='\\r')) line[--n]='\\0';
        if (strcmp(line, SEP)==0) return 1;
        got=1;
        if (row++ >= (rows>2 ? rows-2 : 1)) continue;
        if (n>cols) n=cols;
        fwrite(line,1,n,stdout); putchar('\\n');
    }
    return got ? 2 : 0;
}
static const char *choose_resource(void) {
    char c;
    for (;;) {
        fputs("CAT / select animation\\n0 - Main\\n1 - Mini\\nQ - Quit\\n", stdout); fflush(stdout);
        c=(char)getchar();
        if(c=='0') return "RES/TEXT/3Df.txt";
        if(c=='1') return "RES/TEXT/3Df2.txt";
        if(c=='q'||c=='Q') return NULL;
    }
}
int main(void) {
    const char *path=choose_resource();
    if(!path) return 0;
    FILE *f=fopen(path,"r");
    if(!f){fprintf(stderr,"CAT ERROR: cannot open %s\\n",path);return 2;}
#ifndef _WIN32
    terminal_raw(1);
#endif
    int quit=0;
    while(!quit) {
        int state=show_frame(f);
        if(state==0) { clearerr(f); rewind(f); continue; }
        if(state==2) { clearerr(f); rewind(f); }
        fflush(stdout); pause_ms(FRAME_MS);
        if(key_ready()){int k=read_key(); if(k=='q'||k=='Q'||k==27) quit=1;}
    }
#ifndef _WIN32
    terminal_raw(0);
#endif
    fclose(f); clear_screen(); puts("CAT stopped"); return 0;
}
