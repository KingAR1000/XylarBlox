#include "vr_openxr.h"
#include "vr_xr.h"
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define FAKE(type, value) ((type)(uintptr_t)(value))
#define CHECK(condition) \
    do { \
        if (!(condition)) { \
            fprintf(stderr, "line %d: %s\n", __LINE__, #condition); \
            exit(1); \
        } \
    } while (0)

static int32_t queued_states[8];
static int queued, delivered;
static int focused = 1, connected = 1, trigger_held;
static int sessions, destroyed_instances, view_queries, floor_queries, rate_queries;
static float requested_rate;
static XrTime display_time = 1000000;
static XrPosef head = {{0, 0.38268343f, 0, 0.92387953f}, {1, 2, 3}};
static const float half_eye_distance = 0.032f;

static void queue_state(int32_t state) { queued_states[queued++ % 8] = state; }

static XrResult extensions(const char *layer, uint32_t capacity, uint32_t *count, XrExtensionProperties *out) {
    static const char *const names[] = {"XR_KHR_opengl_enable", "XR_MNDX_egl_enable", "XR_FB_display_refresh_rate"};
    (void)layer;
    *count = 3;
    for (uint32_t index = 0; index < capacity && index < 3; ++index) strcpy(out[index].extensionName, names[index]);
    return XR_SUCCESS;
}
static XrResult create_instance(const XrInstanceCreateInfo *info, XrInstance *out) {
    (void)info;
    if (!connected) return -2;
    *out = FAKE(XrInstance, 1);
    return XR_SUCCESS;
}
static XrResult destroy_instance(XrInstance instance) { (void)instance; ++destroyed_instances; return XR_SUCCESS; }
static XrResult result_name(XrInstance instance, XrResult result, char *out) {
    (void)instance;
    sprintf(out, "result %d", (int)result);
    return XR_SUCCESS;
}
static XrResult get_system(XrInstance instance, const XrSystemGetInfo *info, XrSystemId *out) {
    (void)instance, (void)info;
    *out = 1;
    return XR_SUCCESS;
}
static XrResult eye_sizes(XrInstance instance, XrSystemId system, int32_t type, uint32_t capacity, uint32_t *count,
                          XrViewConfigurationView *out) {
    (void)instance, (void)system, (void)type;
    *count = 2;
    for (uint32_t eye = 0; eye < capacity; ++eye) {
        out[eye].recommendedImageRectWidth = out[eye].recommendedImageRectHeight = 2000;
        out[eye].maxImageRectWidth = out[eye].maxImageRectHeight = 4096;
    }
    return XR_SUCCESS;
}
static XrResult create_session(XrInstance instance, const XrSessionCreateInfo *info, XrSession *out) {
    (void)instance, (void)info;
    ++sessions;
    *out = FAKE(XrSession, 1);
    queue_state(XR_SESSION_STATE_READY);
    queue_state(XR_SESSION_STATE_FOCUSED);
    return XR_SUCCESS;
}
static XrResult create_space(XrSession session, const XrReferenceSpaceCreateInfo *info, XrSpace *out) {
    (void)session;
    *out = FAKE(XrSpace, info->referenceSpaceType);
    return XR_SUCCESS;
}
static XrResult formats(XrSession session, uint32_t capacity, uint32_t *count, int64_t *out) {
    (void)session, (void)capacity;
    *count = 1;
    out[0] = 0x8C43;
    return XR_SUCCESS;
}
static XrResult create_swapchain(XrSession session, const XrSwapchainCreateInfo *info, XrSwapchain *out) {
    (void)session, (void)info;
    *out = FAKE(XrSwapchain, 1);
    return XR_SUCCESS;
}
static XrResult swapchain_images(XrSwapchain chain, uint32_t capacity, uint32_t *count, void *out) {
    (void)chain, (void)capacity, (void)out;
    *count = 3;
    return XR_SUCCESS;
}
static XrResult acquire_image(XrSwapchain chain, const XrSwapchainImageAcquireInfo *info, uint32_t *index) {
    (void)chain, (void)info;
    *index = 0;
    return XR_SUCCESS;
}
static XrResult poll_event(XrInstance instance, XrEventDataBuffer *event) {
    (void)instance;
    if (delivered == queued) return XR_EVENT_UNAVAILABLE;
    XrEventDataSessionStateChanged *changed = (XrEventDataSessionStateChanged *)event;
    changed->type = XR_TYPE_EVENT_DATA_SESSION_STATE_CHANGED;
    changed->state = queued_states[delivered++ % 8];
    return XR_SUCCESS;
}
static XrResult wait_frame(XrSession session, const XrFrameWaitInfo *info, XrFrameState *out) {
    (void)session, (void)info;
    if (!connected) return XR_ERROR_SESSION_LOST;
    out->predictedDisplayTime = display_time += 11111111;
    out->predictedDisplayPeriod = 11111111;
    out->shouldRender = 1;
    return XR_SUCCESS;
}
static XrResult locate_views(XrSession session, const XrViewLocateInfo *info, XrViewState *state, uint32_t capacity,
                             uint32_t *count, XrView *out) {
    (void)session, (void)info, (void)capacity;
    ++view_queries;
    state->viewStateFlags = XR_VIEW_STATE_ORIENTATION_VALID_BIT | XR_VIEW_STATE_POSITION_VALID_BIT;
    *count = 2;
    for (int eye = 0; eye < 2; ++eye) {
        float side = eye ? half_eye_distance : -half_eye_distance;
        float yaw = 2 * atan2f(head.orientation.y, head.orientation.w);
        out[eye].pose = head;
        out[eye].pose.position.x += side * cosf(yaw);
        out[eye].pose.position.z -= side * sinf(yaw);
        out[eye].fov = (XrFovf){-0.8f, 0.8f, 0.8f, -0.8f};
    }
    return XR_SUCCESS;
}
static XrResult locate_space(XrSpace space, XrSpace base, XrTime time, XrSpaceLocation *out) {
    (void)base, (void)time;
    if (space == FAKE(XrSpace, XR_REFERENCE_SPACE_TYPE_STAGE)) ++floor_queries;
    out->locationFlags = XR_SPACE_LOCATION_ORIENTATION_VALID_BIT | XR_SPACE_LOCATION_POSITION_VALID_BIT;
    out->pose = head;
    return XR_SUCCESS;
}
static XrResult string_to_path(XrInstance instance, const char *text, XrPath *out) {
    (void)instance;
    *out = (XrPath)(uintptr_t)text;
    return XR_SUCCESS;
}
static XrResult create_action_set(XrInstance instance, const XrActionSetCreateInfo *info, XrActionSet *out) {
    (void)instance, (void)info;
    *out = FAKE(XrActionSet, 1);
    return XR_SUCCESS;
}
static XrResult create_action(XrActionSet set, const XrActionCreateInfo *info, XrAction *out) {
    (void)set;
    *out = FAKE(XrAction, strcmp(info->actionName, "right_trigger") == 0 ? 2 : 1);
    return XR_SUCCESS;
}
static XrResult create_action_space(XrSession session, const XrActionSpaceCreateInfo *info, XrSpace *out) {
    (void)session, (void)info;
    *out = FAKE(XrSpace, 9);
    return XR_SUCCESS;
}
static XrResult sync_actions(XrSession session, const XrActionsSyncInfo *info) {
    (void)session, (void)info;
    return focused ? XR_SUCCESS : XR_SESSION_NOT_FOCUSED;
}
static XrResult boolean_state(XrSession session, const XrActionStateGetInfo *info, XrActionStateBoolean *out) {
    (void)session, (void)info;
    out->isActive = 1;
    out->currentState = 0;
    return XR_SUCCESS;
}
static XrResult float_state(XrSession session, const XrActionStateGetInfo *info, XrActionStateFloat *out) {
    (void)session;
    out->isActive = 1;
    out->currentState = info->action == FAKE(XrAction, 2) && trigger_held ? 1 : 0;
    return XR_SUCCESS;
}
static XrResult refresh_rates(XrSession session, uint32_t capacity, uint32_t *count, float *out) {
    static const float rates[] = {72, 90, 120};
    (void)session, (void)capacity;
    *count = 3;
    memcpy(out, rates, sizeof rates);
    return XR_SUCCESS;
}
static XrResult current_rate(XrSession session, float *out) { (void)session; ++rate_queries; *out = 90; return XR_SUCCESS; }
static XrResult request_rate(XrSession session, float rate) { (void)session; requested_rate = rate; return XR_SUCCESS; }
static XrResult accept(void) { return XR_SUCCESS; }

static XrResult find_function(XrInstance instance, const char *name, PFN_xrVoidFunction *out) {
    static const struct { const char *name; void *function; } functions[] = {
        {"xrEnumerateInstanceExtensionProperties", extensions}, {"xrCreateInstance", create_instance},
        {"xrDestroyInstance", destroy_instance}, {"xrResultToString", result_name}, {"xrGetSystem", get_system},
        {"xrEnumerateViewConfigurationViews", eye_sizes}, {"xrCreateSession", create_session},
        {"xrCreateReferenceSpace", create_space}, {"xrEnumerateSwapchainFormats", formats},
        {"xrCreateSwapchain", create_swapchain}, {"xrEnumerateSwapchainImages", swapchain_images},
        {"xrAcquireSwapchainImage", acquire_image}, {"xrPollEvent", poll_event}, {"xrWaitFrame", wait_frame},
        {"xrLocateViews", locate_views}, {"xrLocateSpace", locate_space}, {"xrStringToPath", string_to_path},
        {"xrCreateActionSet", create_action_set}, {"xrCreateAction", create_action},
        {"xrCreateActionSpace", create_action_space}, {"xrSyncActions", sync_actions},
        {"xrGetActionStateBoolean", boolean_state}, {"xrGetActionStateFloat", float_state},
        {"xrEnumerateDisplayRefreshRatesFB", refresh_rates}, {"xrGetDisplayRefreshRateFB", current_rate},
        {"xrRequestDisplayRefreshRateFB", request_rate},
    };
    (void)instance;
    *out = (PFN_xrVoidFunction)accept;
    for (unsigned index = 0; index < sizeof functions / sizeof *functions; ++index)
        if (strcmp(functions[index].name, name) == 0) *out = (PFN_xrVoidFunction)functions[index].function;
    return XR_SUCCESS;
}

static int ignore_opengl(void) { return 0; }
static void *open_library(const char *name) { (void)name; return &queued; }
static void *find_symbol(void *library, const char *name) { (void)library, (void)name; return find_function; }
static void *find_opengl(const char *name) { (void)name; return ignore_opengl; }
static void print(const char *line) { fputs(line, stderr); }
static int query_context(void *display, void *context, int name, int *value) {
    (void)display, (void)context, (void)name;
    *value = 1;
    return 1;
}
static int choose_config(void *display, const int *wanted, void **configs, int capacity, int *count) {
    (void)display, (void)wanted, (void)configs, (void)capacity;
    *count = 1;
    return 1;
}
static const VrXrHost host = {open_library, find_symbol, find_opengl, print};
static int start(void) { return vr_xr_start(&host, 0, 0, 0, query_context, choose_config); }

static VrXrViews play_frame(void) {
    static const unsigned int eyes[2] = {1, 2};
    VrXrViews views = {0};
    CHECK(vr_xr_begin_frame());
    CHECK(vr_xr_locate(&views));
    vr_xr_end_frame(eyes, 100, 100);
    return views;
}

int main(void) {
    enum { RIGHT_TRIGGER = 12, FRAMES = 1000 };
    VrXrViews views = {0};
    vr_xr_prefer_display_rate(80);
    CHECK(start() == 1);

    views = play_frame();
    CHECK(requested_rate == 72);
    CHECK(fabsf(views.eye_offset[0][0] + half_eye_distance) < 1e-5f);
    CHECK(fabsf(views.eye_offset[1][0] - half_eye_distance) < 1e-5f);
    CHECK(fabsf(views.eye_offset[0][1]) < 1e-5f && fabsf(views.eye_offset[0][2]) < 1e-5f);

    for (int frame = 1; frame < FRAMES; ++frame) CHECK(play_frame().floor_valid);
    CHECK(view_queries == FRAMES);
    CHECK(floor_queries < FRAMES / 50);
    CHECK(rate_queries < FRAMES / 50);

    trigger_held = 1;
    views = play_frame();
    CHECK(views.changed == 1u << RIGHT_TRIGGER && views.input[RIGHT_TRIGGER] == 1);
    CHECK(play_frame().changed == 0);
    focused = 0;
    views = play_frame();
    CHECK(views.controllers && views.changed == 1u << RIGHT_TRIGGER && views.input[RIGHT_TRIGGER] == 0);
    CHECK(!play_frame().controllers);
    focused = 1;
    CHECK(play_frame().input[RIGHT_TRIGGER] == 1);

    connected = 0;
    CHECK(!vr_xr_begin_frame());
    CHECK(vr_xr_is_lost() && !vr_xr_running());
    CHECK(vr_xr_release_inputs(&views) && views.input[RIGHT_TRIGGER] == 0);
    vr_xr_forget_session();
    CHECK(start() == 0);
    connected = 1;
    CHECK(start() == 1);
    CHECK(play_frame().head_valid);
    CHECK(sessions == 2 && destroyed_instances == 1);

    queue_state(XR_SESSION_STATE_EXITING);
    CHECK(!vr_xr_begin_frame());
    CHECK(!vr_xr_is_lost());
    puts("the headset behaves");
    return 0;
}
