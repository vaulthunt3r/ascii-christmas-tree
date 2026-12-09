#define WIN32_LEAN_AND_MEAN
#define UNICODE
#define _UNICODE
#define WINVER 0x0501
#define _WIN32_WINNT 0x0501
#include <stdint.h>
#include <windows.h>

typedef struct {
    BYTE snow, santa, snowman, wind, palette, pattern, speed;
    BYTE sky, squirrel, fox, hare, colors[7][3];
} SceneOptions;

typedef struct {
    SceneOptions scene;
    BYTE music, volume, melody, forest, forest_volume;
} Settings;

void *tree_new(unsigned cols, unsigned rows, unsigned seed, const SceneOptions *options);
void tree_frame(void *tree, float seconds, const BYTE **cells, const BYTE **glow);
void tree_free(void *tree);
void tree_colors(BYTE palette, BYTE *rgb);
void audio_start(const Settings *settings);
void audio_tick(void);
void audio_stop(void);
void load_settings(Settings *settings);
void show_settings(HWND owner, Settings *settings);
HWND open_scene(HWND owner, BOOL child, BOOL fullscreen, const Settings *settings);
