/* Oracle harness: link upstream tzcode asctime.c; feed EXPLICIT struct tm rows
 * (sec min hour mday mon year wday) and print asctime()'s output (incl '\n'). */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
char *asctime(const struct tm *);
int main(void) {
  char line[256];
  while (fgets(line, sizeof line, stdin)) {
    struct tm tm;
    memset(&tm, 0, sizeof tm);
    if (sscanf(line, "%d %d %d %d %d %d %d", &tm.tm_sec, &tm.tm_min, &tm.tm_hour,
               &tm.tm_mday, &tm.tm_mon, &tm.tm_year, &tm.tm_wday) != 7) continue;
    char *r = asctime(&tm);
    if (r) fputs(r, stdout); else printf("NULL\n");
  }
  return 0;
}
