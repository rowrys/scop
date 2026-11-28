#ifndef UTILS_H
# define UTILS_H

# include <string.h>
# include <stdlib.h>

static inline char*
strdup(const char* str) {
	char*	res;

	res = malloc(strlen(str) + 1);
	if (res)
		strcpy(res, str);
	return (res);
}

#endif
