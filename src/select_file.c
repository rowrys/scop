#include <stddef.h>
#include <stdio.h>
#include <dirent.h>
#include <3ds.h>
#include <stdlib.h>
#include <string.h>

#include "3ds/types.h"

#define pointer_pos_x 0

static void
display_romf() {
	struct dirent*	de;
	DIR*			dir;
	u8				i;

	dir = opendir ("romfs:/");
	i = 1;
	while ((de = readdir(dir)) != NULL) {
		printf("\x1b[%d;2H%s", i, de->d_name);
		i++;
	}
	closedir(dir);
}

static char*
select_file_by_index(u8 idx) {
	char* 			result;
	struct dirent*	de;
	DIR*			dir;
	u8				i;

	dir = opendir ("romfs:/");
	result = NULL;
	i = 0;
	while ((de = readdir(dir)) != NULL && i <= idx) {
		if (i == idx) {
			result = malloc(strlen(de->d_name) + 1);
			strcpy(result, de->d_name);
			return (result);
		}
		i++;
	}
	printf("\x1b[20;20H idx{%d}, i{%d}", idx, i);
	closedir(dir);
	return (result);
}

static inline void
update_selecter(u8 y_pos, s8 delta) {
	printf("\x1b[%d;0H ", y_pos + delta);
	printf("\x1b[%d;%dH>", y_pos, pointer_pos_x);
}

char*
select_obj_file(void) {
	u32		keyDown;
	u8		y_pos;

	y_pos = 2;
	display_romf();
	printf("\x1b[%d;%dH>", y_pos, pointer_pos_x);
	while (aptMainLoop()) {
		hidScanInput();
		keyDown = hidKeysDown();
		if (keyDown & KEY_START)
			break ;
		if (keyDown & KEY_A)
			return (select_file_by_index(y_pos - 1));
		if (keyDown & KEY_UP && y_pos > 0) {
			y_pos--;
			update_selecter(y_pos, 1);
		}
		if (keyDown & KEY_DOWN && y_pos < 30) {
			y_pos++;
			update_selecter(y_pos, -1);
		}

		gfxFlushBuffers();
		gfxSwapBuffers();
		gspWaitForVBlank();
	}
}
