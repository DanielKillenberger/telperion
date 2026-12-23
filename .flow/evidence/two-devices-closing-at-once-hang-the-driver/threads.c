/* Neither Telperion nor wgpu: rounds of eight threads, each opening a Vulkan
 * device, closing it and exiting. `threads <mode> <seconds>`; exits 0 when the
 * rounds keep coming, 3 when none ends for 10 s.
 *   own     an instance a thread, made one at a time
 *   shared  one instance for the process
 *   turns   as own, with the closing in turns too
 *   shared-turns  one instance, devices opened and closed in turns
 *   stay    as own, no thread exits before every device is closed */
#include <pthread.h>
#include <stdatomic.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>

typedef struct { int32_t type; const void *next; uint32_t flags; const void *app; uint32_t layers; const char *const *layer; uint32_t exts; const char *const *ext; } InstanceInfo;
typedef struct { int32_t type; const void *next; uint32_t flags; uint32_t family; uint32_t count; const float *priority; } QueueInfo;
typedef struct { int32_t type; const void *next; uint32_t flags; uint32_t queues; const QueueInfo *queue; uint32_t layers; const char *const *layer; uint32_t exts; const char *const *ext; const void *features; } DeviceInfo;
extern int32_t vkCreateInstance(const InstanceInfo *, const void *, void **);
extern void vkDestroyInstance(void *, const void *);
extern int32_t vkEnumeratePhysicalDevices(void *, uint32_t *, void **);
extern int32_t vkCreateDevice(void *, const DeviceInfo *, const void *, void **);
extern void vkDestroyDevice(void *, const void *);

static atomic_int rounds;
static pthread_mutex_t making = PTHREAD_MUTEX_INITIALIZER, turn = PTHREAD_MUTEX_INITIALIZER;
static pthread_barrier_t together, closed;
static const char *mode;
static void *one_instance;

static void *instance(void) {
    InstanceInfo info = {.type = 1};
    void *made;
    if (vkCreateInstance(&info, NULL, &made)) { fputs("vkCreateInstance refused\n", stderr); _exit(2); }
    return made;
}

static void *request(void *unused) {
    (void)unused;
    int shared = !strncmp(mode, "shared", 6), turns = !strcmp(mode, "turns"), st = !strcmp(mode, "shared-turns");
    void *made = one_instance, *gpu, *device;
    pthread_barrier_wait(&together);
    if (!shared) { pthread_mutex_lock(&making); made = instance(); pthread_mutex_unlock(&making); }
    uint32_t one = 1;
    if (vkEnumeratePhysicalDevices(made, &one, &gpu) < 0 || !one) { fputs("no gpu\n", stderr); _exit(2); }
    float priority = 1;
    QueueInfo queue = {.type = 2, .count = 1, .priority = &priority};
    DeviceInfo wanted = {.type = 3, .queues = 1, .queue = &queue};
    if (st) pthread_mutex_lock(&turn);
    int32_t code = vkCreateDevice(gpu, &wanted, NULL, &device);
    if (code) { fprintf(stderr, "vkCreateDevice %d\n", code); _exit(2); }
    if (st) pthread_mutex_unlock(&turn);
    if (turns) pthread_mutex_lock(&making);
    if (st) pthread_mutex_lock(&turn);
    vkDestroyDevice(device, NULL);
    if (!shared) vkDestroyInstance(made, NULL);
    if (turns) pthread_mutex_unlock(&making);
    if (st) pthread_mutex_unlock(&turn);
    if (!strcmp(mode, "stay")) pthread_barrier_wait(&closed);
    return NULL;
}

static void *run(void *unused) {
    (void)unused;
    for (;;) {
        pthread_t threads[8];
        for (int i = 0; i < 8; i++) pthread_create(&threads[i], NULL, request, NULL);
        for (int i = 0; i < 8; i++) pthread_join(threads[i], NULL);
        atomic_fetch_add(&rounds, 1);
    }
}

int main(int argc, char **argv) {
    mode = argc > 1 ? argv[1] : "own";
    int seconds = argc > 2 ? atoi(argv[2]) : 30, still = 0, was = -1;
    pthread_barrier_init(&together, NULL, 8);
    pthread_barrier_init(&closed, NULL, 8);
    if (!strncmp(mode, "shared", 6)) one_instance = instance();
    pthread_t thread;
    pthread_create(&thread, NULL, run, NULL);
    for (int s = 0; s < seconds; s++) {
        sleep(1);
        int now = rounds;
        still = now == was ? still + 1 : 0;
        was = now;
        if (still >= 10) { printf("%s: STUCK after %d rounds\n", mode, now); fflush(stdout); _exit(3); }
    }
    printf("%s: kept going, %d rounds in %d s\n", mode, rounds, seconds);
    fflush(stdout);
    _exit(0);
}
