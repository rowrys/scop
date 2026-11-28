#include <stddef.h>
#include <stdio.h>
#include <dirent.h>
#include <3ds/types.h>
#include <3ds.h>

#include "utils.h"

#define pointer_pos_x 0

static u8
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
	return (i - 1);
}

static char*
select_file_by_index(u8 idx) {
	struct dirent*	de;
	DIR*			dir;
	u8				i;

	dir = opendir ("romfs:/");
	i = 0;
	while ((de = readdir(dir)) != NULL && i <= idx) {
		if (i == idx) {
			closedir(dir);
			return (strdup(de->d_name));
		}
		i++;
	}
	closedir(dir);
	return (NULL);
}

static inline void
update_selecter(u8 y_pos, s8 delta) {
	printf("\x1b[%d;0H ", y_pos + delta);
	printf("\x1b[%d;%dH>", y_pos, pointer_pos_x);
}

char*
select_obj_file(void) {
	u32	keyDown;
	u8	y_pos;
	u8	nb_files;

	y_pos = 2;
	nb_files = display_romf();
	printf("\x1b[%d;%dH>", y_pos, pointer_pos_x);
	while (aptMainLoop()) {
		hidScanInput();
		keyDown = hidKeysDown();
		if (keyDown & KEY_START)
			break ;
		else if (keyDown & KEY_A)
			return (select_file_by_index(y_pos - 1));
		else if (keyDown & KEY_UP && y_pos > 0) {
			y_pos--;
			update_selecter(y_pos, 1);
		}
		else if (keyDown & KEY_DOWN && y_pos < nb_files) {
			y_pos++;
			update_selecter(y_pos, -1);
		}

		gfxFlushBuffers();
		gfxSwapBuffers();
		gspWaitForVBlank();
	}
	return (NULL);
}
