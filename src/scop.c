#include <3ds.h>
#include <stdio.h>

int
main(void) {
	u32	kDown;

	gfxInitDefault();
	consoleInit(GFX_TOP, NULL);
	printf("\x1b[16;20HHello World!");
	printf("\x1b[30;16HPress Start to exit.");
	while (aptMainLoop()) {
		hidScanInput();
		kDown = hidKeysDown();
		if (kDown & KEY_START)
			break ;
		gfxFlushBuffers();
		gfxSwapBuffers();
		gspWaitForVBlank();
	}
	gfxExit();
	return (0);
}
