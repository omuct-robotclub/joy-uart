use std::{sync::Arc, time::Duration};

use anyhow::{Context as _, Result, ensure};
use rclrs::{
    Context, CreateBasicExecutor, IntoPrimitiveOptions, RclrsErrorFilter, SpinOptions, ToLogParams,
};
use ros_env::sensor_msgs::msg::Joy;

// The 11-byte packed SerialPacket needs one COBS code byte and one delimiter.
const FRAME_LEN: usize = 13;

unsafe extern "C" {
    fn joy_uart_encode(
        axes: *const f32,
        axes_len: usize,
        buttons: *const i32,
        buttons_len: usize,
        frame: *mut u8,
        frame_capacity: usize,
    ) -> usize;
}

fn encode<'a>(axes: &[f32], buttons: &[i32], frame: &'a mut [u8; FRAME_LEN]) -> Option<&'a [u8]> {
    // SAFETY: All pointers point to slices valid for the supplied lengths, and
    // the C code writes at most frame.len() bytes and retains no pointers.
    let len = unsafe {
        joy_uart_encode(
            axes.as_ptr(),
            axes.len(),
            buttons.as_ptr(),
            buttons.len(),
            frame.as_mut_ptr(),
            frame.len(),
        )
    };
    frame.get(..len).filter(|frame| !frame.is_empty())
}

fn main() -> Result<()> {
    let context = Context::default_from_env()?;
    let mut executor = context.create_basic_executor();
    let node = executor.create_node("joy_uart")?;

    let device = node
        .declare_parameter("serial_port")
        .default(Arc::<str>::from("/dev/ttyUSB0"))
        .read_only()?
        .get();
    let baud_rate = node
        .declare_parameter("baud_rate")
        .default(115_200_i64)
        .read_only()?
        .get();
    let baud_rate = u32::try_from(baud_rate).context("baud_rate must fit in u32")?;
    ensure!(baud_rate > 0, "baud_rate must be positive");

    let mut port = serialport::new(device.as_ref(), baud_rate)
        .timeout(Duration::from_millis(100))
        .open()
        .with_context(|| format!("failed to open {device} at {baud_rate} baud"))?;

    let worker = node.create_worker(());
    let logger = node.logger().clone();
    let mut needs_delimiter = false;
    let _subscription = worker.create_subscription(
        "joy".qos(rclrs::QOS_PROFILE_SENSOR_DATA.keep_last(1)),
        move |joy: Joy| {
            let mut buffer = [0; FRAME_LEN];
            let Some(frame) = encode(&joy.axes, &joy.buttons, &mut buffer) else {
                rclrs::log_warn!(
                    logger.throttle(Duration::from_secs(5)),
                    "Skipping Joy with invalid axis values or too few axes/buttons"
                );
                return;
            };

            // Terminate any partial frame left on the wire by a previous error.
            let delimiter: &[u8] = if needs_delimiter { &[0] } else { &[] };
            let result = port
                .write_all(delimiter)
                .and_then(|()| port.write_all(frame));
            needs_delimiter = result.is_err();
            if let Err(error) = result {
                rclrs::log_error!(
                    logger.throttle(Duration::from_secs(5)),
                    "UART write failed: {error}"
                );
            }
        },
    )?;

    rclrs::log_info!(node.logger(), "Opened {device} at {baud_rate} baud");
    executor.spin(SpinOptions::default()).first_error()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_joy_as_checksummed_cobs_frame() {
        let axes = [1.0, -1.0, 0.5, 0.0, 0.5, 1.0];
        let mut buttons = [0; 14];
        buttons[1] = 1; // Cross
        buttons[6] = 1; // D-pad left
        buttons[13] = 1; // Options

        let mut buffer = [0; FRAME_LEN];
        let expected = [5, 0xaa, 127, 129, 63, 7, 127, 255, 2, 2, 8, 227, 0];
        assert_eq!(encode(&axes, &buttons, &mut buffer), Some(&expected[..]));
    }

    #[test]
    fn rejects_invalid_joy() {
        let mut buffer = [0; FRAME_LEN];
        assert!(encode(&[0.0; 5], &[0; 14], &mut buffer).is_none());
        assert!(encode(&[0.0; 6], &[0; 13], &mut buffer).is_none());
        assert!(encode(&[0.0, 0.0, 0.0, 0.0, -1.0, 0.0], &[0; 14], &mut buffer).is_none());
        assert!(encode(&[f32::NAN; 6], &[0; 14], &mut buffer).is_none());
    }
}
