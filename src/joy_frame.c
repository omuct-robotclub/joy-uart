#include "cobs/cobs.h"
#include "controller/controller_transport.h"

static bool in_range(float value, float min, float max) {
  return min <= value && value <= max;
}

size_t joy_uart_encode(const float* axes, size_t axes_len,
                       const int32_t* buttons, size_t buttons_len,
                       uint8_t* frame, size_t frame_capacity) {
  if (axes_len <= OM_CONTROLLER_AXIS_R2 ||
      buttons_len <= OM_CONTROLLER_BUTTON_INDEX_OPTIONS) {
    return 0;
  }

  ControllerData data =
      om_ctrl_data_from_ros_joy(axes, axes_len, buttons, buttons_len);

  // Reject non-finite or out-of-range values before C's float-to-int casts.
  if (!in_range(data.left_x, -1.0f, 1.0f) ||
      !in_range(data.left_y, -1.0f, 1.0f) ||
      !in_range(data.right_x, -1.0f, 1.0f) ||
      !in_range(data.right_y, -1.0f, 1.0f) ||
      !in_range(data.l2_trigger, 0.0f, 1.0f) ||
      !in_range(data.r2_trigger, 0.0f, 1.0f)) {
    return 0;
  }

  SerialPacket packet = om_ctrl_serial_packet_from_data(&data);
  size_t frame_len = frame_capacity;
  if (!om_cobs_encode((const uint8_t*)&packet, sizeof(packet), frame,
                      &frame_len)) {
    return 0;
  }
  return frame_len;
}
