#include "legacy.h"
#include <mmsystem.h>

enum { RATE = 22050, SAMPLES = 2048, BLOCKS = 4 };
typedef struct {
    const short *data;
    DWORD count, position;
    int gain;
} Track;

static HWAVEOUT output;
static WAVEHDR headers[BLOCKS];
static short buffers[BLOCKS][SAMPLES];
static Track tracks[2];
static const BYTE gains[] = {10, 25, 50, 75, 100};

static Track track(int id, BYTE volume) {
    Track t = {0};
    HRSRC res = FindResourceW(NULL, MAKEINTRESOURCEW(id), RT_RCDATA);
    if (res) {
        t.data = (const short *)LockResource(LoadResource(NULL, res));
        t.count = SizeofResource(NULL, res) / sizeof(short);
        t.gain = gains[volume];
    }
    return t;
}

void audio_tick(void) {
    if (!output)
        return;
    for (int i = 0; i < BLOCKS; ++i) {
        WAVEHDR *h = &headers[i];
        if (!(h->dwFlags & WHDR_PREPARED) || (h->dwFlags & WHDR_INQUEUE))
            continue;
        for (int j = 0; j < SAMPLES; ++j) {
            int sample = 0;
            for (int layer = 0; layer < 2; ++layer) {
                Track *t = &tracks[layer];
                if (!t->data || !t->count)
                    continue;
                sample += t->data[t->position++] * t->gain / 100;
                if (t->position == t->count)
                    t->position = 0;
            }
            buffers[i][j] = (short)max(-32768, min(32767, sample));
        }
        waveOutWrite(output, h, sizeof(*h));
    }
}

void audio_stop(void) {
    if (!output)
        return;
    waveOutReset(output);
    for (int i = 0; i < BLOCKS; ++i) {
        if (headers[i].dwFlags & WHDR_PREPARED)
            waveOutUnprepareHeader(output, &headers[i], sizeof(WAVEHDR));
    }
    waveOutClose(output);
    output = NULL;
}

void audio_start(const Settings *s) {
    audio_stop();
    ZeroMemory(tracks, sizeof(tracks));
    if (s->music)
        tracks[0] = track(201 + s->melody, s->volume);
    if (s->forest)
        tracks[1] = track(203, s->forest_volume);
    if (!tracks[0].data && !tracks[1].data)
        return;
    WAVEFORMATEX fmt = {WAVE_FORMAT_PCM, 1, RATE, RATE * 2, 2, 16, 0};
    if (waveOutOpen(&output, WAVE_MAPPER, &fmt, 0, 0, CALLBACK_NULL) != MMSYSERR_NOERROR) {
        output = NULL;
        return;
    }
    ZeroMemory(headers, sizeof(headers));
    for (int i = 0; i < BLOCKS; ++i) {
        headers[i].lpData = (LPSTR)buffers[i];
        headers[i].dwBufferLength = sizeof(buffers[i]);
        if (waveOutPrepareHeader(output, &headers[i], sizeof(WAVEHDR)) != MMSYSERR_NOERROR) {
            audio_stop();
            return;
        }
    }
    audio_tick();
}
