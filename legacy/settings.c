#include "legacy.h"
#include <commdlg.h>

static const WCHAR key_name[] = L"Software\\AsciiChristmasTree";
static const WCHAR value_name[] = L"LegacySettings1";

static void defaults(Settings *s) {
    Settings initial = {{2, 2, 1, 1, 0, 0, 2, 1, 1, 1, 1, {{0}}}, 1, 1, 0, 0, 1};
    *s = initial;
    tree_colors(0, s->scene.colors[0]);
    const BYTE stars[6] = {255, 221, 123, 168, 199, 223};
    CopyMemory(s->scene.colors[5], stars, sizeof(stars));
}

void load_settings(Settings *s) {
    defaults(s);
    HKEY key;
    if (RegOpenKeyExW(HKEY_CURRENT_USER, key_name, 0, KEY_QUERY_VALUE, &key) != ERROR_SUCCESS)
        return;
    Settings saved;
    DWORD type = 0, size = sizeof(saved);
    LONG result = RegQueryValueExW(key, value_name, NULL, &type, (BYTE *)&saved, &size);
    RegCloseKey(key);
    if (result != ERROR_SUCCESS || type != REG_BINARY || size != sizeof(saved))
        return;
    SceneOptions *o = &saved.scene;
    if (o->snow < 4 && o->santa < 4 && o->wind < 3 && o->palette < 5 && o->pattern < 4 && o->speed < 5 &&
        saved.volume < 5 && saved.forest_volume < 5 && saved.melody < 2)
        *s = saved;
}

static BOOL save(const Settings *s) {
    HKEY key;
    if (RegCreateKeyExW(HKEY_CURRENT_USER, key_name, 0, NULL, 0, KEY_SET_VALUE, NULL, &key, NULL) != ERROR_SUCCESS)
        return FALSE;
    LONG result = RegSetValueExW(key, value_name, 0, REG_BINARY, (const BYTE *)s, sizeof(*s));
    RegCloseKey(key);
    return result == ERROR_SUCCESS;
}

static Settings draft;
typedef struct {
    int id;
    BYTE *value;
    const WCHAR *choices[6];
} Combo;
static const Combo combos[] = {
    {1103, &draft.scene.snow, {L"Off", L"Light", L"Moderate", L"Heavy"}},
    {1104, &draft.scene.santa, {L"Off", L"20 seconds", L"45 seconds", L"90 seconds"}},
    {1107, &draft.scene.wind, {L"Calm", L"Breeze", L"Gusts"}},
    {1110, &draft.scene.palette, {L"Classic", L"Ruby and gold", L"Ice", L"Warm white", L"Custom"}},
    {1111, &draft.scene.pattern, {L"Traveling wave", L"Breathe", L"Twinkle", L"Steady"}},
    {1112, &draft.scene.speed, {L"Slowest", L"Slow", L"Normal", L"Fast", L"Fastest"}},
    {1102, &draft.volume, {L"10%", L"25%", L"50%", L"75%", L"100%"}},
    {1132, &draft.forest_volume, {L"10%", L"25%", L"50%", L"75%", L"100%"}},
    {1130, &draft.melody, {L"Christmas bells", L"Snowlight"}}};
typedef struct {
    int id;
    BYTE *value;
} Check;
static const Check checks[] = {{1101, &draft.music},          {1131, &draft.forest},
                               {1105, &draft.scene.snowman},  {1134, &draft.scene.sky},
                               {1135, &draft.scene.squirrel}, {1136, &draft.scene.fox},
                               {1137, &draft.scene.hare}};

static void refresh(HWND h, BOOL init) {
    for (unsigned i = 0; i < ARRAYSIZE(combos); ++i) {
        const Combo *c = &combos[i];
        if (init)
            for (int j = 0; c->choices[j]; ++j)
                SendDlgItemMessageW(h, c->id, CB_ADDSTRING, 0, (LPARAM)c->choices[j]);
        SendDlgItemMessageW(h, c->id, CB_SETCURSEL, *c->value, 0);
    }
    for (unsigned i = 0; i < ARRAYSIZE(checks); ++i)
        CheckDlgButton(h, checks[i].id, *checks[i].value ? BST_CHECKED : BST_UNCHECKED);
    EnableWindow(GetDlgItem(h, 1112), draft.scene.pattern != 3);
    InvalidateRect(h, NULL, FALSE);
}

static COLORREF swatch(int i) {
    BYTE palette[5][3];
    const BYTE *rgb = draft.scene.colors[i];
    if (i < 5 && draft.scene.palette < 4) {
        tree_colors(draft.scene.palette, palette[0]);
        rgb = palette[i];
    }
    return RGB(rgb[0], rgb[1], rgb[2]);
}

static INT_PTR CALLBACK dialog(HWND h, UINT msg, WPARAM wp, LPARAM lp) {
    static COLORREF custom[16];
    switch (msg) {
    case WM_INITDIALOG:
        draft = *(Settings *)lp;
        refresh(h, TRUE);
        return TRUE;
    case WM_CLOSE:
        EndDialog(h, IDCANCEL);
        return TRUE;
    case WM_DRAWITEM: {
        DRAWITEMSTRUCT *item = (DRAWITEMSTRUCT *)lp;
        if (item->CtlID < 1120 || item->CtlID > 1126)
            break;
        HBRUSH brush = CreateSolidBrush(swatch(item->CtlID - 1120));
        FillRect(item->hDC, &item->rcItem, brush);
        FrameRect(item->hDC, &item->rcItem, (HBRUSH)GetStockObject(BLACK_BRUSH));
        if (item->itemState & ODS_FOCUS)
            DrawFocusRect(item->hDC, &item->rcItem);
        DeleteObject(brush);
        return TRUE;
    }
    case WM_COMMAND: {
        int id = LOWORD(wp);
        if (id == IDCANCEL) {
            EndDialog(h, id);
            return TRUE;
        }
        if (id == IDOK) {
            if (save(&draft))
                EndDialog(h, id);
            else
                MessageBoxW(h, L"Could not save screen saver settings.", L"ASCII Christmas Tree", MB_ICONERROR);
            return TRUE;
        }
        if (id == 1133) {
            defaults(&draft);
            refresh(h, FALSE);
            return TRUE;
        }
        if (id == 1106) {
            open_scene(h, FALSE, FALSE, &draft);
            return TRUE;
        }
        if (id >= 1120 && id <= 1126) {
            int i = id - 1120;
            CHOOSECOLORW cc = {0};
            cc.lStructSize = sizeof(cc);
            cc.hwndOwner = h;
            cc.rgbResult = swatch(i);
            cc.lpCustColors = custom;
            cc.Flags = CC_RGBINIT | CC_FULLOPEN;
            if (ChooseColorW(&cc)) {
                if (i < 5 && draft.scene.palette < 4) {
                    tree_colors(draft.scene.palette, draft.scene.colors[0]);
                    draft.scene.palette = 4;
                }
                BYTE *p = draft.scene.colors[i];
                p[0] = GetRValue(cc.rgbResult);
                p[1] = GetGValue(cc.rgbResult);
                p[2] = GetBValue(cc.rgbResult);
                refresh(h, FALSE);
            }
            return TRUE;
        }
        for (unsigned i = 0; i < ARRAYSIZE(combos); ++i)
            if (id == combos[i].id && HIWORD(wp) == CBN_SELCHANGE) {
                LRESULT n = SendDlgItemMessageW(h, id, CB_GETCURSEL, 0, 0);
                if (n != CB_ERR)
                    *combos[i].value = (BYTE)n;
                refresh(h, FALSE);
                return TRUE;
            }
        for (unsigned i = 0; i < ARRAYSIZE(checks); ++i)
            if (id == checks[i].id) {
                *checks[i].value = IsDlgButtonChecked(h, id) == BST_CHECKED;
                return TRUE;
            }
    }
    }
    return FALSE;
}
void show_settings(HWND owner, Settings *settings) {
    DialogBoxParamW(GetModuleHandleW(NULL), MAKEINTRESOURCEW(101), owner, dialog, (LPARAM)settings);
}
