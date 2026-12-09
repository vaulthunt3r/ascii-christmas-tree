#include "legacy.h"
#include <shellapi.h>
#include <stdlib.h>

enum { CW = 7, CH = 14, GLYPHS = 95 };
static const WCHAR class_name[] = L"AsciiChristmasTreeLegacy";
static struct {
    Settings settings;
    HWND owner;
    BOOL child, full;
    POINT mouse;
    DWORD start;
    unsigned seed;
    int cols, rows;
    void *tree;
    HBITMAP bitmap;
    DWORD *pixels;
} view;
static BYTE ink[GLYPHS][CH][CW];

static HBITMAP surface(int width, int height, DWORD **bits) {
    BITMAPINFO info = {0};
    info.bmiHeader.biSize = sizeof(BITMAPINFOHEADER);
    info.bmiHeader.biWidth = width;
    info.bmiHeader.biHeight = -height;
    info.bmiHeader.biPlanes = 1;
    info.bmiHeader.biBitCount = 32;
    return CreateDIBSection(NULL, &info, DIB_RGB_COLORS, (void **)bits, NULL, 0);
}

static BOOL make_glyphs(void) {
    DWORD *bits;
    HBITMAP atlas = surface(CW * GLYPHS, CH, &bits);
    HDC dc = CreateCompatibleDC(NULL);
    HFONT font = CreateFontW(-13, 0, 0, 0, FW_NORMAL, FALSE, FALSE, FALSE, ANSI_CHARSET, OUT_DEFAULT_PRECIS,
                             CLIP_DEFAULT_PRECIS, ANTIALIASED_QUALITY, FIXED_PITCH, L"Lucida Console");
    BOOL ready = atlas && dc && font;
    if (ready) {
        HGDIOBJ old = SelectObject(dc, atlas), old_font = SelectObject(dc, font);
        SetTextColor(dc, RGB(255, 255, 255));
        SetBkColor(dc, RGB(0, 0, 0));
        for (int g = 0; g < GLYPHS; ++g) {
            WCHAR ch = (WCHAR)(g + 32);
            RECT rect = {g * CW, 0, (g + 1) * CW, CH};
            ExtTextOutW(dc, rect.left, 0, ETO_CLIPPED | ETO_OPAQUE, &rect, &ch, 1, NULL);
        }
        GdiFlush();
        for (int g = 0; g < GLYPHS; ++g)
            for (int y = 0; y < CH; ++y)
                for (int x = 0; x < CW; ++x)
                    ink[g][y][x] = (BYTE)bits[y * GLYPHS * CW + g * CW + x];
        SelectObject(dc, old_font);
        SelectObject(dc, old);
    }
    if (font)
        DeleteObject(font);
    if (dc)
        DeleteDC(dc);
    if (atlas)
        DeleteObject(atlas);
    return ready;
}

static void clear_view(void) {
    tree_free(view.tree);
    view.tree = NULL;
    if (view.bitmap)
        DeleteObject(view.bitmap);
    view.bitmap = NULL;
    view.pixels = NULL;
}

static BOOL layout(int width, int height) {
    // Cap the software framebuffer on large desktops. The preview keeps enough rows for detailed sprites.
    int rows = max(40, min(70, height / 12));
    int cols = max(24, min(320, MulDiv(width, rows * 2, height)));
    if (view.tree && rows == view.rows && cols == view.cols)
        return TRUE;
    clear_view();
    view.bitmap = surface(cols * CW, rows * CH, &view.pixels);
    if (!view.bitmap)
        return FALSE;
    view.cols = cols;
    view.rows = rows;
    view.tree = tree_new(cols, rows, view.seed, &view.settings.scene);
    return view.tree != NULL;
}

static DWORD rgb(int r, int g, int b) { return ((DWORD)r << 16) | ((DWORD)g << 8) | (DWORD)b; }

static void paint(HDC dc, int width, int height) {
    if (width <= 0 || height <= 0 || !layout(width, height))
        return;
    int stride = view.cols * CW;
    float seconds = (float)(GetTickCount() - view.start) * 0.001f;
    const BYTE *cells, *glow;
    tree_frame(view.tree, seconds, &cells, &glow);
    for (int y = 0; y < view.rows; ++y) {
        int sky_r = 5 + 7 * y / view.rows, sky_g = 9 + 14 * y / view.rows, sky_b = 19 + 10 * y / view.rows;
        for (int x = 0; x < view.cols; ++x) {
            int n = (y * view.cols + x) * 4;
            const BYTE *light = glow + n;
            int r = sky_r + light[0] / 3, g = sky_g + light[1] / 3, b = sky_b + light[2] / 3;
            DWORD bg = rgb(r, g, b);
            for (int py = 0; py < CH; ++py) {
                DWORD *line = view.pixels + (y * CH + py) * stride + x * CW;
                for (int px = 0; px < CW; ++px)
                    line[px] = bg;
            }
        }
        for (int x = 0; x < view.cols; ++x) {
            int n = (y * view.cols + x) * 4;
            const BYTE *p = cells + n;
            if (!p[3] || p[3] >= GLYPHS)
                continue;
            int left = x * CW;
            if (view.settings.scene.wind)
                left += ((int)glow[n + 3] - 128) * CW / 96;
            for (int py = 0; py < CH; ++py) {
                DWORD *line = view.pixels + (y * CH + py) * stride;
                for (int px = 0; px < CW; ++px) {
                    int pos = left + px, a = ink[p[3]][py][px];
                    if (!a || (unsigned)pos >= (unsigned)stride)
                        continue;
                    DWORD bg = line[pos];
                    int r = (bg >> 16) & 255, g = (bg >> 8) & 255, b = bg & 255;
                    line[pos] = rgb(r + (p[0] - r) * a / 255, g + (p[1] - g) * a / 255, b + (p[2] - b) * a / 255);
                }
            }
        }
    }
    BITMAPINFO info = {0};
    info.bmiHeader.biSize = sizeof(BITMAPINFOHEADER);
    info.bmiHeader.biWidth = stride;
    info.bmiHeader.biHeight = -view.rows * CH;
    info.bmiHeader.biPlanes = 1;
    info.bmiHeader.biBitCount = 32;
    SetStretchBltMode(dc, COLORONCOLOR);
    StretchDIBits(dc, 0, 0, width, height, 0, 0, stride, view.rows * CH, view.pixels, &info, DIB_RGB_COLORS,
                  SRCCOPY);
}

static LRESULT CALLBACK window_proc(HWND h, UINT msg, WPARAM wp, LPARAM lp) {
    switch (msg) {
    case WM_CREATE:
        GetCursorPos(&view.mouse);
        view.start = GetTickCount();
        view.seed = view.start;
        SetTimer(h, 1, 50, NULL);
        if (!view.child)
            audio_start(&view.settings);
        return 0;
    case WM_TIMER:
        audio_tick();
        InvalidateRect(h, NULL, FALSE);
        return 0;
    case WM_ERASEBKGND:
        return 1;
    case WM_PRINT:
    case WM_PRINTCLIENT: {
        RECT r;
        GetClientRect(h, &r);
        paint((HDC)wp, r.right, r.bottom);
        return 0;
    }
    case WM_PAINT: {
        RECT r;
        PAINTSTRUCT ps;
        HDC dc = BeginPaint(h, &ps);
        GetClientRect(h, &r);
        paint(dc, r.right, r.bottom);
        EndPaint(h, &ps);
        return 0;
    }
    case WM_SETCURSOR:
        if (view.full) {
            SetCursor(NULL);
            return TRUE;
        }
        break;
    case WM_SYSCOMMAND:
        if (view.full && (wp & 0xfff0) == SC_SCREENSAVE)
            return 0;
        break;
    case WM_MOUSEMOVE: {
        POINT pt;
        if (view.full && GetCursorPos(&pt) && (abs(pt.x - view.mouse.x) > 6 || abs(pt.y - view.mouse.y) > 6))
            DestroyWindow(h);
        return 0;
    }
    case WM_KEYDOWN:
    case WM_SYSKEYDOWN:
        if (view.full || (!view.child && wp == VK_ESCAPE))
            DestroyWindow(h);
        return 0;
    case WM_LBUTTONDOWN:
    case WM_RBUTTONDOWN:
    case WM_MBUTTONDOWN:
    case WM_MOUSEWHEEL:
        if (view.full)
            DestroyWindow(h);
        return 0;
    case WM_DESTROY:
        KillTimer(h, 1);
        audio_stop();
        clear_view();
        if (view.owner && !view.child) {
            EnableWindow(view.owner, TRUE);
            SetActiveWindow(view.owner);
        } else
            PostQuitMessage(0);
        return 0;
    }
    return DefWindowProcW(h, msg, wp, lp);
}

HWND open_scene(HWND owner, BOOL child, BOOL full, const Settings *settings) {
    view.owner = owner;
    view.child = child;
    view.full = full;
    view.settings = *settings;
    DWORD style = full ? WS_POPUP : (child ? WS_CHILD : WS_OVERLAPPEDWINDOW);
    int x = CW_USEDEFAULT, y = CW_USEDEFAULT, w = 800, h = 550;
    if (full) {
        x = GetSystemMetrics(SM_XVIRTUALSCREEN);
        y = GetSystemMetrics(SM_YVIRTUALSCREEN);
        w = GetSystemMetrics(SM_CXVIRTUALSCREEN);
        h = GetSystemMetrics(SM_CYVIRTUALSCREEN);
    } else if (child) {
        RECT r;
        if (!IsWindow(owner) || !GetClientRect(owner, &r))
            return NULL;
        x = y = 0;
        w = r.right;
        h = r.bottom;
    }
    HWND hwnd = CreateWindowExW(full ? WS_EX_TOPMOST : 0, class_name, L"ASCII Christmas Tree", style, x, y, w, h,
                                owner, NULL, GetModuleHandleW(NULL), NULL);
    if (hwnd) {
        if (owner && !child)
            EnableWindow(owner, FALSE);
        ShowWindow(hwnd, SW_SHOW);
    }
    return hwnd;
}

void entry(void) {
    int argc = 0;
    WCHAR **argv = CommandLineToArgvW(GetCommandLineW(), &argc);
    WCHAR mode = L'c';
    HWND owner = NULL;
    if (argv && argc > 1) {
        const WCHAR *s = argv[1];
        if (*s == L'/' || *s == L'-')
            ++s;
        mode = *s | 32;
        if (*s)
            ++s;
        if (*s == L':')
            ++s;
        if (!*s && argc > 2)
            s = argv[2];
        owner = (HWND)(UINT_PTR)wcstoul(s, NULL, 0);
    }
    if (argv)
        LocalFree(argv);
    Settings settings;
    load_settings(&settings);
    WNDCLASSW wc = {0};
    wc.lpfnWndProc = window_proc;
    wc.hInstance = GetModuleHandleW(NULL);
    wc.hCursor = LoadCursorW(NULL, IDC_ARROW);
    wc.lpszClassName = class_name;
    wc.hIcon = LoadIconW(wc.hInstance, MAKEINTRESOURCEW(1));
    if (!RegisterClassW(&wc) || !make_glyphs())
        ExitProcess(1);
    if (mode == L'c')
        show_settings(owner, &settings);
    else if (mode == L's' || mode == L'w' || mode == L'p' || mode == L'l') {
        BOOL child = mode == L'p' || mode == L'l';
        if (!open_scene(child ? owner : NULL, child, mode == L's', &settings))
            ExitProcess(1);
        MSG msg;
        while (GetMessageW(&msg, NULL, 0, 0) > 0) {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    ExitProcess(0);
}
