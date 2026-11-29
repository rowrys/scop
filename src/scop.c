#include <3ds.h>
#include <stddef.h>
#include <stdlib.h>
#include <sys/types.h>
#include <sys/unistd.h>
#include <dirent.h>
#include <stdio.h>

#include "3ds/types.h"
#include "rust/scop_rust.h"
#include "scop_rust.h"
#include "select_file.h"

static inline bool
init() {
	gfxInitDefault();
	consoleInit(GFX_TOP, NULL);
	if (romfsInit())
		return (1);
	return (0);
}

static inline void
destroy() {
	romfsExit();
	gfxExit();
}

int
main(void) {
	u8		keyDown;
	char*	name_file;
	u8*		array;
	size_t	len;
	size_t	capacity;

	if (init())
		return (1);
	name_file = select_obj_file();
	printf("\x1b[10;0H%s was selected, from rust{%d}", name_file, hello_rust());
	free(name_file);
	get_vec(&len, &capacity, &array);
	for (size_t i = 0; i < len; i++)
		printf("\x1b[%d;0H%d", i + 1, array[i]);
	destroy_vec(len, capacity, array);
	while (aptMainLoop()) {
		hidScanInput();
		keyDown = hidKeysDown();
		if (keyDown & KEY_START)
			break ;
		gfxFlushBuffers();
		gfxSwapBuffers();
		gspWaitForVBlank();
	}
	destroy();
	return (0);
}
