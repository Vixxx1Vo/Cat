#define _POSIX_C_SOURCE 200809L
/* C99 streaming terminal port. Run from repository root. */
#include <stdio.h>
#include <string.h>
#include <time.h>
#ifdef _WIN32
#include <conio.h>
#include <windows.h>
#else
#include <sys/select.h>
#include <termios.h>
#include <unistd.h>
#include <sys/ioctl.h>
#endif
#define RESOURCE "RES/TEXT/3Df.txt"
#define LINE_CAP 128
static void pause_ms(unsigned n) {
#ifdef _WIN32
 Sleep(n);
#else
 struct timespec t={(time_t)(n/1000),(long)(n%1000)*1000000L}; nanosleep(&t,0);
#endif
}
static int key_ready(void) {
#ifdef _WIN32
 return _kbhit();
#else
 fd_set f; struct timeval tv={0,0}; FD_ZERO(&f); FD_SET(0,&f); return select(1,&f,0,0,&tv)>0;
#endif
}
static int read_key(void) {
#ifdef _WIN32
 return _getch();
#else
 struct termios oldt,raw; tcgetattr(0,&oldt); raw=oldt; raw.c_lflag&=(tcflag_t)~(ICANON|ECHO);
 tcsetattr(0,TCSANOW,&raw); int c=getchar(); tcsetattr(0,TCSANOW,&oldt); return c;
#endif
}
static void log_error(const char *s) {
 FILE *f=fopen("CRUSH.log","a"); if(f){fprintf(f,"C port: %s\n",s);fclose(f);}
}
int main(int argc,char **argv) {
 const char *path=argc>1?argv[1]:RESOURCE;
 FILE *f=fopen(path,"r"); char line[LINE_CAP]; int quit=0;
 if(!f){log_error("cannot open animation resource");fprintf(stderr,"CAT: resource error\n");return 2;}
 { FILE *m=fopen(".cat-running","r"); if(m){fclose(m);log_error("previous run ended unexpectedly");} }
 { FILE *m=fopen(".cat-running","w"); if(m){fputs("running\n",m);fclose(m);} }
 log_error("session started");
 puts("CAT C99 | Q: quit");
 while(!quit) {
  printf("\033[H\033[2J");
  while(fgets(line,sizeof line,f)) { if(strncmp(line,"---FRAME---",11)==0) break; fputs(line,stdout); }
  fflush(stdout); pause_ms(100);
  if(key_ready()){int c=read_key();if(c=='q'||c=='Q'||c==27)quit=1;}
  if(feof(f)){clearerr(f);rewind(f);}
 }
 fclose(f); remove(".cat-running"); return 0;
}static unsigned term_size(int want_columns) {
#ifdef _WIN32
 CONSOLE_SCREEN_BUFFER_INFO info;
 if(GetConsoleScreenBufferInfo(GetStdHandle(STD_OUTPUT_HANDLE),&info)) {
  return want_columns ? (unsigned)(info.srWindow.Right-info.srWindow.Left+1)
                      : (unsigned)(info.srWindow.Bottom-info.srWindow.Top+1);
 }
#else
 struct winsize ws;
 if(ioctl(STDOUT_FILENO,TIOCGWINSZ,&ws)==0) {
  unsigned n=want_columns ? ws.ws_col : ws.ws_row;
  if(n) return n;
 }
#endif
 return want_columns ? 80u : 24u;
}
static void show_frame(FILE *f) {
    char line[LINE_CAP];
    const unsigned cols=term_size(1), rows=term_size(0);
    unsigned row=0;
    printf("\\033[H\\033[2J");
    while (fgets(line, sizeof line, f)) {
        if (strncmp(line, "---FRAME---", 11) == 0) break;
        if (row++ >= (rows > 2 ? rows-2 : 1)) continue;
        for (unsigned col=0; line[col] && line[col]!='\\n'; ++col)
            if (col < cols) putchar(line[col]);
        putchar('\\n');
    }
    fflush(stdout);
}

int main(int argc,char **argv) {
 const char *path=argc>1?argv[1]:RESOURCE;
 FILE *f=fopen(path,"r"); char line[LINE_CAP]; int quit=0;
 if(!f){log_error("cannot open animation resource");fprintf(stderr,"CAT: resource error\n");return 2;}
 { FILE *m=fopen(".cat-running","r"); if(m){fclose(m);log_error("previous run ended unexpectedly");} }
 { FILE *m=fopen(".cat-running","w"); if(m){fputs("running\n",m);fclose(m);} }
 log_error("session started");
 puts("CAT C99 | Q: quit");
 while(!quit) {
  printf("\033[H\033[2J");
  while(fgets(line,sizeof line,f)) { if(strncmp(line,"---FRAME---",11)==0) break; fputs(line,stdout); }
  fflush(stdout); pause_ms(100);
  if(key_ready()){int c=read_key();if(c=='q'||c=='Q'||c==27)quit=1;}
  if(feof(f)){clearerr(f);rewind(f);}
 }
 fclose(f); remove(".cat-running"); return 0;
}
