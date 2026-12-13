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
destroy(t_vec_obj* vec_obj) {
	destroy_vec_obj(vec_obj);
	romfsExit();
	gfxExit();
}

void
rust_log(u8 pos_x, u8 pos_y,  const char *msg) {
	printf("\x1b[%d;%dH[RUST] %s\n", pos_y, pos_x, msg);
}

int
main(void) {
	u8			keyDown;
	char*		name_file;
	bool		parsing_error;
	t_vec_obj	vec_obj;

	if (init())
		return (1);
	name_file = select_obj_file();
	printf("\x1b[10;0H%s was selected", name_file);
	parsing_error = parse_obj(name_file, &vec_obj);
	free(name_file);
	if (!parsing_error) {
		for (size_t i = 0; i < vec_obj.vertex.len; i += 3)
			printf("\x1b[%d;%dH[C] %f %f %f\n", i + 4, 0, vec_obj.vertex.array[i], vec_obj.vertex.array[i + 1], vec_obj.vertex.array[i + 2]);
	}
	while (aptMainLoop()) {
		hidScanInput();
		keyDown = hidKeysDown();
		if (keyDown & KEY_START)
			break ;
		gfxFlushBuffers();
		gfxSwapBuffers();
		gspWaitForVBlank();
	}
	destroy(&vec_obj);
	return (0);
}
