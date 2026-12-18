#include <3ds.h>
#include <citro3d.h>
#include <math.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#include <strings.h>
#include <sys/_types.h>
#include <sys/types.h>
#include <sys/unistd.h>
#include <dirent.h>
#include <stdio.h>

#include "3ds/allocator/linear.h"
#include "3ds/types.h"
#include "rust/scop_rust.h"
#include "select_file.h"

#include "vshader_shbin.h"

#define CLEAR_COLOR 0x68B0D8FF

#define VERTEX_LEN 4

#define DISPLAY_TRANSFER_FLAGS \
	(GX_TRANSFER_FLIP_VERT(0) | GX_TRANSFER_OUT_TILED(0) | GX_TRANSFER_RAW_COPY(0) | \
	GX_TRANSFER_IN_FORMAT(GX_TRANSFER_FMT_RGBA8) | GX_TRANSFER_OUT_FORMAT(GX_TRANSFER_FMT_RGB8) | \
	GX_TRANSFER_SCALING(GX_TRANSFER_SCALE_NO))

	
static DVLB_s*			vshader_dvlb;
static shaderProgram_s	program;
static int				uLoc_projection;
static C3D_Mtx			projection;
	
static void*	vbo_data;
uint16_t*		ibo;

static inline bool
init() {
	gfxInitDefault();
	consoleInit(GFX_BOTTOM, NULL);
	C3D_Init(C3D_DEFAULT_CMDBUF_SIZE);
	if (romfsInit())
		return (1);
	return (0);
}

static inline void
destroy(t_vec_obj* vec_obj) {
	destroy_vec_obj(vec_obj);
	C3D_Fini();
	linearFree(vbo_data);
	linearFree(ibo);

	// Free the shader program
	shaderProgramFree(&program);
	DVLB_Free(vshader_dvlb);
	romfsExit();
	gfxExit();
}

void
rust_log(u8 pos_x, u8 pos_y,  const char *msg) {
	printf("\x1b[%d;%dH[RUST] %s\n", pos_y, pos_x, msg);
}

static void
sceneInit(t_vec_obj* vec_obj) {
	C3D_AttrInfo*	attrInfo;
	C3D_BufInfo*	bufInfo;
	C3D_TexEnv*		env;
	const size_t	vbo_data_size = vec_obj->vertex.len * sizeof(float);
	const size_t	ibo_size = vec_obj->face.info.len * 3 * sizeof(float);
	
	// Load the vertex shader, create a shader program and bind it
	vshader_dvlb = DVLB_ParseFile((u32*)vshader_shbin, vshader_shbin_size);
	shaderProgramInit(&program);
	shaderProgramSetVsh(&program, &vshader_dvlb->DVLE[0]);
	C3D_BindProgram(&program);

	// Get the location of the uniforms
	uLoc_projection = shaderInstanceGetUniformLocation(program.vertexShader, "projection");

	// Configure attributes for use with the vertex shader
	attrInfo = C3D_GetAttrInfo();
	AttrInfo_Init(attrInfo);
	AttrInfo_AddLoader(attrInfo, 0, GPU_FLOAT, VERTEX_LEN); // v0=position
	AttrInfo_AddFixed(attrInfo, 1); // v1=color

	// Set the fixed attribute (color) to solid white
	C3D_FixedAttribSet(1, 1.0, 0.0, 1.0, 1.0);

	// Compute the projection matrix
	// Mtx_PerspTilt(&projection, 65.0, 400.0 / 240.0, 0.1, 100.0, true);
	// Mtx_PerspStereoTilt(&projection, C3D_AngleFromDegrees(40.0f), C3D_AspectRatioTop, 0.01f, 1000.0f, iod, 2.0f, false);
	// Mtx_PerspTilt(&projection, C3D_AngleFromDegrees(85.0f), C3D_AspectRatioTop, 0.1f, 100.0f, true);
	
	// center_obj();
	// Mtx_OrthoTilt(&projection, 0.0, 400.0, 0.0, 240.0, 0.0, 1.0, true);

	// Mtx_OrthoTilt(&projection, 0.0, 400.0, 0.0, 240.0, -10.0, 10.0, true);

	// bzero(projection.m, sizeof(float) * 16);
	// projection.m[0] = 0.727539;
	// projection.m[5] = 1.091309;
	// projection.m[10] = -1.002002;
	// projection.m[14] = -0.2002;
	// projection.m[11] = -1;
	printf("laaaaaaaaaaaaaaaaa\n");
	for (size_t i = 0; i < 4; i++) {
		for (size_t j = 0; j < 4; j++)
			printf("%f ", projection.m[i + j * 4]);
		printf("\n");
	}

	// Create the VBO (vertex buffer object)
	printf("vbo_data_size{%zu}\n", vbo_data_size);
	vbo_data = linearAlloc(vbo_data_size);
	memcpy(vbo_data, vec_obj->vertex.array, vbo_data_size);
	ibo = linearAlloc(ibo_size);
	memcpy(ibo, vec_obj->face.table.array, ibo_size);

	// Configure buffers
	bufInfo = C3D_GetBufInfo();
	BufInfo_Init(bufInfo);
	BufInfo_Add(bufInfo, vbo_data, VERTEX_LEN * sizeof(float), 1, 0x0);

	// Configure the first fragment shading substage to just pass through the vertex color
	// See https://www.opengl.org/sdk/docs/man2/xhtml/glTexEnv.xml for more insight
	env = C3D_GetTexEnv(0);
	C3D_TexEnvInit(env);
	C3D_TexEnvSrc(env, C3D_Both, GPU_PRIMARY_COLOR, 0, 0);
	C3D_TexEnvFunc(env, C3D_Both, GPU_REPLACE);
}

static void
sceneRender(t_vec_obj* vec_obj, uint16_t* ibo) {
	// Update the uniforms
	C3D_FVUnifMtx4x4(GPU_VERTEX_SHADER, uLoc_projection, &projection);

	// Draw the VBO
	// C3D_DrawArrays(GPU_TRIANGLES, 0, vec_obj->vertex.len / VERTEX_LEN);
	C3D_DrawElements(GPU_TRIANGLES, 3 * vec_obj->face.info.len, C3D_UNSIGNED_SHORT, ibo);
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
		for (size_t i = 0; i < vec_obj.vertex.len; i += 4)
			printf("\x1b[%d;%dH[C] %f %f %f %f", (i / 4) + 1, 0, vec_obj.vertex.array[i], vec_obj.vertex.array[i + 1], vec_obj.vertex.array[i + 2], vec_obj.vertex.array[i + 3]);
		printf("[C] vec_obj.face.info.len{%zu}", vec_obj.face.info.len);
	}

	C3D_RenderTarget* target = C3D_RenderTargetCreate(240, 400, GPU_RB_RGBA8, GPU_RB_DEPTH24_STENCIL8);
	C3D_RenderTargetSetOutput(target, GFX_TOP, GFX_LEFT, DISPLAY_TRANSFER_FLAGS);

	if (!parsing_error)
		sceneInit(&vec_obj);

	while (aptMainLoop()) {
		hidScanInput();
		keyDown = hidKeysDown();
		if (keyDown & KEY_START)
			break ;

		if (!parsing_error) {
			C3D_FrameBegin(C3D_FRAME_SYNCDRAW);
				C3D_RenderTargetClear(target, C3D_CLEAR_ALL, CLEAR_COLOR, 0);
				C3D_FrameDrawOn(target);
				sceneRender(&vec_obj, ibo);
			C3D_FrameEnd(0);
		}
	}
	destroy(&vec_obj);
	return (0);
}
