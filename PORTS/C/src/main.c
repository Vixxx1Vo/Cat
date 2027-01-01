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
}
