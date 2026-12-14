project('scop', 'c',
  version : '0.1.0',
  default_options : ['warning_level=3', 'optimization=3']
)

meson_root = meson.current_source_dir()
devkitpro = run_command('sh', '-c', 'echo "${DEVKITPRO:-/opt/devkitpro}"', check : true).stdout().strip()
ctrulib = devkitpro / 'libctru'
tools_bin = devkitpro / 'tools/bin'
picasso = find_program('picasso', dirs : [tools_bin], required : true)
bin2s = find_program('bin2s', dirs : [tools_bin], required : true)

smdhtool = find_program('smdhtool', dirs : [tools_bin], required : true)
three_dsxtool = find_program('3dsxtool', dirs : [tools_bin], required : true)

rust_lib_path = meson_root / 'rust/target/armv6k-nintendo-3ds/debug/libscop_rust.a'

rust_lib_target = custom_target('build_rust_lib',
  output : 'libscop_rust.a',
  build_always_stale : true,
  command : [
    'sh', '-e', '-c',
    'cd "' + meson_root / 'rust' + '" && cargo 3ds build --target-dir ./target && ln -sf "' + rust_lib_path + '" "@OUTPUT@"'
  ]
)

# .v.pica -> .shbin
vshader_shbin = custom_target('vshader_shbin',
  input : 'shaders/vshader.v.pica',
  output : 'vshader.shbin',
  command : [picasso, '-o', '@OUTPUT@', '@INPUT@']
)

# .shbin -> .s + .h (via bin2s)
vshader_bin2s = custom_target('vshader_bin2s',
  input : vshader_shbin,
  output : ['vshader_shbin.s', 'vshader_shbin.h'],
  command : [
    'sh', '-c',
    '"$1" -a 32 -H "$3" "$2" > "$4"',
    '--', bin2s, '@INPUT@', '@OUTPUT1@', '@OUTPUT0@'
  ]
)

inc_dirs = include_directories(
  'include',
  'include/rust',
  ctrulib / 'include'
)

c_sources = files(
  'src/scop.c',
  'src/select_file.c'
)

lib_paths_args = [
  '-L' + meson.current_build_dir(),
  '-L' + (ctrulib / 'lib')
]

link_libs_args = [
  '-Wl,--start-group',
  rust_lib_path,
  '-lcitro3d',
  '-lctru',
  '-lm',
  '-Wl,--end-group',
  '-Wl,-Map,' + (meson.current_build_dir() / 'scop.map')
]

scop_elf = executable('scop',
  sources : [c_sources, vshader_bin2s], # <-- Ajout de vshader_bin2s ici
  link_depends : rust_lib_target,
  include_directories : inc_dirs,
  link_args : lib_paths_args + link_libs_args,
)

default_icon = ctrulib / 'default_icon.png'

scop_smdh = custom_target('scop.smdh',
  output : 'scop.smdh',
  command : [smdhtool, '--create', meson.project_name(), 'scop 3DS', 'mewen', default_icon, '@OUTPUT@']
)

romfs_dir = meson_root / 'romfs'
has_romfs = run_command('test', '-d', romfs_dir, check : false).returncode() == 0

if has_romfs
  dsx_args = [three_dsxtool, '@INPUT0@', '@OUTPUT@', '--smdh=@INPUT1@', '--romfs=' + romfs_dir]
else
  dsx_args = [three_dsxtool, '@INPUT0@', '@OUTPUT@', '--smdh=@INPUT1@']
endif

scop_3dsx = custom_target('scop.3dsx',
  input : [scop_elf, scop_smdh],
  output : 'scop.3dsx',
  command : dsx_args,
  build_always_stale : true,
  build_by_default : true
)

run_target('run',
  depends : scop_3dsx,
  command : ['flatpak', 'run', 'org.citra_emu.citra', scop_3dsx]
)

run_target('gdb',
  depends : scop_elf,
  command : ['arm-none-eabi-gdb', '-nx', scop_elf, '-ex', 'target remote localhost,:6767']
)
