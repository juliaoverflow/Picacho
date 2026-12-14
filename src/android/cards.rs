//! OpenPGP cards and PIV keys on Android (`sync::phone_cards`): the Java side
//! (`SmartCards`) finds a key held to the phone (NFC reader mode) and opens
//! smart card readers plugged in (USB host); CCID is framed here
//! (`sync::ccid`).
use super::{call_java, with_java};
use crate::sync::ccid::{self, Bulk};
use crate::sync::phone_cards::{Link, Nfc, NfcState, Platform};
use jni::{
    JValue, jni_sig, jni_str,
    objects::{JByteArray, JObjectArray, JString},
};
use std::time::Duration;

pub(crate) struct Android;

pub(crate) static ANDROID: Android = Android;

impl Platform for Android {
    fn usb_available(&self) -> bool {
        // Nearly every Android phone is a USB host; one that isn't lists
        // no readers.
        true
    }
    fn usb_readers(&self) -> Vec<String> {
        call_java("SmartCards.usbReaders", |env, java| {
            let names = env
                .call_static_method(
                    &java.cards,
                    jni_str!("usbReaders"),
                    jni_sig!("(Landroid/content/Context;)[Ljava/lang/String;"),
                    &[JValue::Object(java.context.as_obj())],
                )?
                .l()?;
            // Safety: `usbReaders` returns a String[].
            let names = unsafe { JObjectArray::<JString>::from_raw(env, names.into_raw()) };
            let mut out = Vec::new();
            for i in 0..names.len(env)? {
                let name = names.get_element(env, i)?;
                out.push(name.to_string());
            }
            Ok(out)
        })
        .unwrap_or_default()
    }

    fn usb_open(&self, name: &str) -> Result<Box<dyn Link>, String> {
        let opened = call_java("SmartCards.usbOpen", |env, java| {
            let jname = env.new_string(name)?;
            let answer = env
                .call_static_method(
                    &java.cards,
                    jni_str!("usbOpen"),
                    jni_sig!("(Ljava/lang/String;)[B"),
                    &[JValue::Object(&jname)],
                )?
                .l()?;
            if answer.is_null() {
                return Ok(None);
            }
            // Safety: `usbOpen` returns a byte[].
            let answer = unsafe { JByteArray::from_raw(env, answer.into_raw()) };
            env.convert_byte_array(&answer).map(Some)
        })
        .flatten()
        .ok_or_else(|| t!("security-keys-connection-lost").to_owned())?;
        let (&interface, raw) = opened
            .split_first()
            .ok_or_else(|| t!("security-keys-connection-lost").to_owned())?;
        let close = Closing(name.to_owned());
        let descriptor = ccid::descriptor(raw, interface)
            .ok_or_else(|| t!("security-keys-reader-unsupported").to_owned())?;
        let mut reader = ccid::Reader::new(
            Endpoints {
                name: name.to_owned(),
            },
            descriptor,
        );
        reader.power_on()?;
        Ok(Box::new(UsbCard {
            reader,
            _close: close,
        }))
    }

    fn nfc(&self) -> Nfc {
        let state = call_java("SmartCards.nfc", |env, java| {
            env.call_static_method(
                &java.cards,
                jni_str!("nfc"),
                jni_sig!("(Landroid/content/Context;)I"),
                &[JValue::Object(java.context.as_obj())],
            )?
            .i()
        });
        match state {
            Some(2) => Nfc::On,
            Some(1) => Nfc::Off,
            _ => Nfc::Missing,
        }
    }

    fn nfc_begin(&self, _prompt: &str) -> bool {
        call_java("SmartCards.begin", |env, java| {
            env.call_static_method(&java.cards, jni_str!("begin"), jni_sig!("()Z"), &[])?
                .z()
        })
        .unwrap_or(false)
    }

    fn nfc_poll(&self) -> NfcState {
        let state = call_java("SmartCards.poll", |env, java| {
            env.call_static_method(&java.cards, jni_str!("poll"), jni_sig!("()I"), &[])?
                .i()
        });
        match state {
            Some(0) => NfcState::Looking,
            Some(1) => NfcState::Connected,
            _ => NfcState::Ended,
        }
    }

    fn nfc_link(&self) -> Box<dyn Link> {
        let extended = call_java("SmartCards.nfcExtended", |env, java| {
            env.call_static_method(&java.cards, jni_str!("nfcExtended"), jni_sig!("()Z"), &[])?
                .z()
        })
        .unwrap_or(false);
        Box::new(Tag { extended })
    }

    fn nfc_end(&self, _error: Option<&str>) {
        with_java("SmartCards.end", |env, java| {
            env.call_static_method(&java.cards, jni_str!("end"), jni_sig!("()V"), &[])
                .map(drop)
        });
    }

    fn system_sheet(&self) -> bool {
        false
    }
}

/// The key held to the phone.
struct Tag {
    extended: bool,
}

impl Link for Tag {
    fn transmit(&mut self, apdu: &[u8]) -> Result<Vec<u8>, String> {
        call_java("SmartCards.nfcTransceive", |env, java| {
            let bytes = env.byte_array_from_slice(apdu)?;
            let answer = env
                .call_static_method(
                    &java.cards,
                    jni_str!("nfcTransceive"),
                    jni_sig!("([B)[B"),
                    &[JValue::Object(&bytes)],
                )?
                .l()?;
            if answer.is_null() {
                return Ok(None);
            }
            // Safety: `nfcTransceive` returns a byte[].
            let answer = unsafe { JByteArray::from_raw(env, answer.into_raw()) };
            env.convert_byte_array(&answer).map(Some)
        })
        .flatten()
        .filter(|a| a.len() >= 2)
        .ok_or_else(|| t!("security-keys-connection-lost").to_owned())
    }
    fn extended(&self) -> bool {
        self.extended
    }
}

/// A plugged-in reader's bulk endpoints, through Java.
struct Endpoints {
    name: String,
}

impl Bulk for Endpoints {
    fn write(&self, data: &[u8]) -> Result<(), String> {
        let written = call_java("SmartCards.usbWrite", |env, java| {
            let name = env.new_string(&self.name)?;
            let bytes = env.byte_array_from_slice(data)?;
            env.call_static_method(
                &java.cards,
                jni_str!("usbWrite"),
                jni_sig!("(Ljava/lang/String;[B)Z"),
                &[JValue::Object(&name), JValue::Object(&bytes)],
            )?
            .z()
        });
        if written == Some(true) {
            Ok(())
        } else {
            Err(t!("security-keys-connection-lost").into())
        }
    }

    fn read(&self, timeout: Duration) -> Result<Option<Vec<u8>>, String> {
        let ms = i32::try_from(timeout.as_millis())
            .unwrap_or(i32::MAX)
            .max(1);
        // Java answers null when nothing came, an empty array when the
        // reader is gone.
        let read = call_java("SmartCards.usbRead", |env, java| {
            let name = env.new_string(&self.name)?;
            let read = env
                .call_static_method(
                    &java.cards,
                    jni_str!("usbRead"),
                    jni_sig!("(Ljava/lang/String;I)[B"),
                    &[JValue::Object(&name), JValue::Int(ms)],
                )?
                .l()?;
            if read.is_null() {
                return Ok(None);
            }
            // Safety: `usbRead` returns a byte[].
            let read = unsafe { JByteArray::from_raw(env, read.into_raw()) };
            env.convert_byte_array(&read).map(Some)
        })
        .ok_or_else(|| t!("security-keys-connection-lost").to_owned())?;
        match read {
            None => Ok(None),
            Some(bytes) if bytes.is_empty() => Err(t!("security-keys-connection-lost").into()),
            Some(bytes) => Ok(Some(bytes)),
        }
    }
}

/// A plugged-in key, powered on.
struct UsbCard {
    reader: ccid::Reader<Endpoints>,
    _close: Closing,
}

impl Link for UsbCard {
    fn transmit(&mut self, apdu: &[u8]) -> Result<Vec<u8>, String> {
        self.reader.transmit(apdu)
    }
    fn extended(&self) -> bool {
        self.reader.extended()
    }
}

impl Drop for UsbCard {
    fn drop(&mut self) {
        self.reader.power_off();
    }
}

/// Lets go of a reader once its card is dropped (or failed to open).
struct Closing(String);

impl Drop for Closing {
    fn drop(&mut self) {
        let name = self.0.clone();
        with_java("SmartCards.usbClose", |env, java| {
            let name = env.new_string(&name)?;
            env.call_static_method(
                &java.cards,
                jni_str!("usbClose"),
                jni_sig!("(Ljava/lang/String;)V"),
                &[JValue::Object(&name)],
            )
            .map(drop)
        });
    }
}
