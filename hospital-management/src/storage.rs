use std::collections::HashMap;
use std::fs;
use std::path::Path;

use crate::errors::HospitalError;
use crate::models::{Appointment, AppointmentStatus, Doctor, Gender, Patient, PatientStatus};
use crate::services::{AppointmentService, DoctorService, PatientService};

/// Central container owning the patient, doctor, and appointment services,
/// with pure-Rust JSON persistence.
#[derive(Debug, Default)]
pub struct HospitalStorage {
    pub patients: PatientService,
    pub doctors: DoctorService,
    pub appointments: AppointmentService,
}

impl HospitalStorage {
    /// Creates a new empty `HospitalStorage`.
    pub fn new() -> Self {
        Self::default()
    }

    /// Saves all patients, doctors, and appointments to a JSON file at `path`.
    pub fn save_to_json<P: AsRef<Path>>(&self, path: P) -> Result<(), HospitalError> {
        let json = self.to_json_string();
        fs::write(path, json)?;
        Ok(())
    }

    /// Loads patients, doctors, and appointments from a JSON file at `path`.
    pub fn load_from_json<P: AsRef<Path>>(path: P) -> Result<Self, HospitalError> {
        let content = fs::read_to_string(path)?;
        Self::from_json_string(&content)
    }

    /// Serializes all stored records into a pretty-printed JSON string.
    pub fn to_json_string(&self) -> String {
        let mut out = String::from("{\n");

        out.push_str("  \"patients\": [\n");
        let patients = self.patients.get_all_patients();
        for (idx, p) in patients.iter().enumerate() {
            let comma = if idx + 1 < patients.len() { "," } else { "" };
            out.push_str(&format!(
                "    {{\"patient_id\": {}, \"name\": \"{}\", \"age\": {}, \"phone\": \"{}\", \"gender\": \"{}\", \"status\": \"{}\"}}{}\n",
                p.patient_id,
                escape_json(&p.name),
                p.age,
                escape_json(&p.phone),
                p.gender,
                p.status,
                comma
            ));
        }
        out.push_str("  ],\n");

        out.push_str("  \"doctors\": [\n");
        let doctors = self.doctors.get_all_doctors();
        for (idx, d) in doctors.iter().enumerate() {
            let comma = if idx + 1 < doctors.len() { "," } else { "" };
            out.push_str(&format!(
                "    {{\"doctor_id\": {}, \"name\": \"{}\", \"specialization\": \"{}\", \"consultation_fee\": {:.2}, \"availability\": {}}}{}\n",
                d.doctor_id,
                escape_json(&d.name),
                escape_json(&d.specialization),
                d.consultation_fee,
                d.availability,
                comma
            ));
        }
        out.push_str("  ],\n");

        out.push_str("  \"appointments\": [\n");
        let appts = self.appointments.get_all_appointments();
        for (idx, a) in appts.iter().enumerate() {
            let comma = if idx + 1 < appts.len() { "," } else { "" };
            out.push_str(&format!(
                "    {{\"appointment_id\": {}, \"patient_id\": {}, \"doctor_id\": {}, \"appointment_date\": \"{}\", \"appointment_time\": \"{}\", \"status\": \"{}\"}}{}\n",
                a.appointment_id,
                a.patient_id,
                a.doctor_id,
                escape_json(&a.appointment_date),
                escape_json(&a.appointment_time),
                a.status,
                comma
            ));
        }
        out.push_str("  ]\n}");
        out
    }

    /// Parses a JSON string into a `HospitalStorage` instance.
    pub fn from_json_string(input: &str) -> Result<Self, HospitalError> {
        let mut parser = JsonParser::new(input);
        let root = parser.parse_value()?;
        parser.skip_whitespace();
        if !parser.is_eof() {
            return Err(HospitalError::StorageError(
                "Unexpected trailing content in JSON file.".to_string(),
            ));
        }

        let root_obj = root.as_object()?;

        let mut patients_vec = Vec::new();
        if let Some(patients_val) = root_obj.get("patients") {
            for item in patients_val.as_array()? {
                let obj = item.as_object()?;
                let patient = Patient {
                    patient_id: req_u32(obj, "patient_id")?,
                    name: req_string(obj, "name")?,
                    age: req_u8(obj, "age")?,
                    phone: req_string(obj, "phone")?,
                    gender: Gender::from_str_input(&req_string(obj, "gender")?)
                        .map_err(HospitalError::StorageError)?,
                    status: PatientStatus::from_str_input(&req_string(obj, "status")?)
                        .map_err(HospitalError::StorageError)?,
                };
                patients_vec.push(patient);
            }
        }

        let mut doctors_vec = Vec::new();
        if let Some(doctors_val) = root_obj.get("doctors") {
            for item in doctors_val.as_array()? {
                let obj = item.as_object()?;
                let doctor = Doctor {
                    doctor_id: req_u32(obj, "doctor_id")?,
                    name: req_string(obj, "name")?,
                    specialization: req_string(obj, "specialization")?,
                    consultation_fee: req_f64(obj, "consultation_fee")?,
                    availability: req_bool(obj, "availability")?,
                };
                doctors_vec.push(doctor);
            }
        }

        let mut appts_vec = Vec::new();
        if let Some(appts_val) = root_obj.get("appointments") {
            for item in appts_val.as_array()? {
                let obj = item.as_object()?;
                let appt = Appointment {
                    appointment_id: req_u32(obj, "appointment_id")?,
                    patient_id: req_u32(obj, "patient_id")?,
                    doctor_id: req_u32(obj, "doctor_id")?,
                    appointment_date: req_string(obj, "appointment_date")?,
                    appointment_time: req_string(obj, "appointment_time")?,
                    status: AppointmentStatus::from_str_input(&req_string(obj, "status")?)
                        .map_err(HospitalError::StorageError)?,
                };
                appts_vec.push(appt);
            }
        }

        Ok(Self {
            patients: PatientService::with_patients(patients_vec),
            doctors: DoctorService::with_doctors(doctors_vec),
            appointments: AppointmentService::with_appointments(appts_vec),
        })
    }
}

fn escape_json(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

#[derive(Debug)]
enum JsonValue {
    Bool(bool),
    Number(f64),
    Str(String),
    Array(Vec<JsonValue>),
    Object(HashMap<String, JsonValue>),
}

impl JsonValue {
    fn as_object(&self) -> Result<&HashMap<String, JsonValue>, HospitalError> {
        match self {
            JsonValue::Object(map) => Ok(map),
            _ => Err(HospitalError::StorageError(
                "Expected JSON object.".to_string(),
            )),
        }
    }

    fn as_array(&self) -> Result<&Vec<JsonValue>, HospitalError> {
        match self {
            JsonValue::Array(arr) => Ok(arr),
            _ => Err(HospitalError::StorageError(
                "Expected JSON array.".to_string(),
            )),
        }
    }
}

fn req_field<'a>(
    obj: &'a HashMap<String, JsonValue>,
    key: &str,
) -> Result<&'a JsonValue, HospitalError> {
    obj.get(key)
        .ok_or_else(|| HospitalError::StorageError(format!("Missing field '{}'.", key)))
}

fn req_string(obj: &HashMap<String, JsonValue>, key: &str) -> Result<String, HospitalError> {
    match req_field(obj, key)? {
        JsonValue::Str(s) => Ok(s.clone()),
        _ => Err(HospitalError::StorageError(format!(
            "Field '{}' must be a string.",
            key
        ))),
    }
}

fn req_bool(obj: &HashMap<String, JsonValue>, key: &str) -> Result<bool, HospitalError> {
    match req_field(obj, key)? {
        JsonValue::Bool(b) => Ok(*b),
        _ => Err(HospitalError::StorageError(format!(
            "Field '{}' must be a boolean.",
            key
        ))),
    }
}

fn req_f64(obj: &HashMap<String, JsonValue>, key: &str) -> Result<f64, HospitalError> {
    match req_field(obj, key)? {
        JsonValue::Number(n) => Ok(*n),
        _ => Err(HospitalError::StorageError(format!(
            "Field '{}' must be a number.",
            key
        ))),
    }
}

fn req_u32(obj: &HashMap<String, JsonValue>, key: &str) -> Result<u32, HospitalError> {
    let n = req_f64(obj, key)?;
    if n < 0.0 || n.fract() != 0.0 || n > u32::MAX as f64 {
        return Err(HospitalError::StorageError(format!(
            "Field '{}' must be a valid u32 integer.",
            key
        )));
    }
    Ok(n as u32)
}

fn req_u8(obj: &HashMap<String, JsonValue>, key: &str) -> Result<u8, HospitalError> {
    let n = req_f64(obj, key)?;
    if n < 0.0 || n.fract() != 0.0 || n > u8::MAX as f64 {
        return Err(HospitalError::StorageError(format!(
            "Field '{}' must be a valid u8 integer.",
            key
        )));
    }
    Ok(n as u8)
}

struct JsonParser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> JsonParser<'a> {
    fn new(input: &'a str) -> Self {
        Self {
            bytes: input.as_bytes(),
            pos: 0,
        }
    }

    fn is_eof(&self) -> bool {
        self.pos >= self.bytes.len()
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn next_byte(&mut self) -> Option<u8> {
        let b = self.peek()?;
        self.pos += 1;
        Some(b)
    }

    fn skip_whitespace(&mut self) {
        while let Some(b) = self.peek() {
            if b.is_ascii_whitespace() {
                self.pos += 1;
            } else {
                break;
            }
        }
    }

    fn parse_value(&mut self) -> Result<JsonValue, HospitalError> {
        self.skip_whitespace();
        match self.peek() {
            Some(b'{') => self.parse_object(),
            Some(b'[') => self.parse_array(),
            Some(b'"') => self.parse_string().map(JsonValue::Str),
            Some(b't') => self.parse_literal(b"true", JsonValue::Bool(true)),
            Some(b'f') => self.parse_literal(b"false", JsonValue::Bool(false)),
            Some(b'-') | Some(b'0'..=b'9') => self.parse_number(),
            Some(other) => Err(HospitalError::StorageError(format!(
                "Unexpected character '{}' at byte {}.",
                other as char, self.pos
            ))),
            None => Err(HospitalError::StorageError(
                "Unexpected end of JSON input.".to_string(),
            )),
        }
    }

    fn parse_literal(&mut self, expected: &[u8], value: JsonValue) -> Result<JsonValue, HospitalError> {
        if self.bytes[self.pos..].starts_with(expected) {
            self.pos += expected.len();
            Ok(value)
        } else {
            Err(HospitalError::StorageError(format!(
                "Invalid JSON literal at byte {}.",
                self.pos
            )))
        }
    }

    fn parse_object(&mut self) -> Result<JsonValue, HospitalError> {
        self.next_byte(); // '{'
        let mut map = HashMap::new();
        self.skip_whitespace();
        if self.peek() == Some(b'}') {
            self.next_byte();
            return Ok(JsonValue::Object(map));
        }

        loop {
            self.skip_whitespace();
            let key = self.parse_string()?;
            self.skip_whitespace();
            if self.next_byte() != Some(b':') {
                return Err(HospitalError::StorageError(format!(
                    "Expected ':' after object key at byte {}.",
                    self.pos
                )));
            }
            let val = self.parse_value()?;
            map.insert(key, val);
            self.skip_whitespace();
            match self.next_byte() {
                Some(b',') => continue,
                Some(b'}') => break,
                _ => {
                    return Err(HospitalError::StorageError(format!(
                        "Expected ',' or '}}' in JSON object at byte {}.",
                        self.pos
                    )));
                }
            }
        }
        Ok(JsonValue::Object(map))
    }

    fn parse_array(&mut self) -> Result<JsonValue, HospitalError> {
        self.next_byte(); // '['
        let mut arr = Vec::new();
        self.skip_whitespace();
        if self.peek() == Some(b']') {
            self.next_byte();
            return Ok(JsonValue::Array(arr));
        }

        loop {
            arr.push(self.parse_value()?);
            self.skip_whitespace();
            match self.next_byte() {
                Some(b',') => continue,
                Some(b']') => break,
                _ => {
                    return Err(HospitalError::StorageError(format!(
                        "Expected ',' or ']' in JSON array at byte {}.",
                        self.pos
                    )));
                }
            }
        }
        Ok(JsonValue::Array(arr))
    }

    fn parse_string(&mut self) -> Result<String, HospitalError> {
        if self.next_byte() != Some(b'"') {
            return Err(HospitalError::StorageError(format!(
                "Expected '\"' at byte {}.",
                self.pos
            )));
        }
        let start = self.pos;
        let mut has_escape = false;
        while let Some(b) = self.peek() {
            if b == b'"' {
                let raw = std::str::from_utf8(&self.bytes[start..self.pos])
                    .map_err(|e| HospitalError::StorageError(e.to_string()))?;
                self.pos += 1;
                if !has_escape {
                    return Ok(raw.to_string());
                }
                return unescape_json_str(raw);
            }
            if b == b'\\' {
                has_escape = true;
                self.pos += 1;
                if self.pos >= self.bytes.len() {
                    break;
                }
            }
            self.pos += 1;
        }
        Err(HospitalError::StorageError(
            "Unterminated JSON string.".to_string(),
        ))
    }

    fn parse_number(&mut self) -> Result<JsonValue, HospitalError> {
        let start = self.pos;
        while let Some(b) = self.peek() {
            if b.is_ascii_digit() || matches!(b, b'-' | b'+' | b'.' | b'e' | b'E') {
                self.pos += 1;
            } else {
                break;
            }
        }
        let num_str = std::str::from_utf8(&self.bytes[start..self.pos])
            .map_err(|e| HospitalError::StorageError(e.to_string()))?;
        let parsed: f64 = num_str.parse().map_err(|_| {
            HospitalError::StorageError(format!("Invalid JSON number '{}'.", num_str))
        })?;
        Ok(JsonValue::Number(parsed))
    }
}

fn unescape_json_str(raw: &str) -> Result<String, HospitalError> {
    let mut out = String::with_capacity(raw.len());
    let mut chars = raw.chars();
    while let Some(ch) = chars.next() {
        if ch != '\\' {
            out.push(ch);
            continue;
        }
        match chars.next() {
            Some('"') => out.push('"'),
            Some('\\') => out.push('\\'),
            Some('/') => out.push('/'),
            Some('n') => out.push('\n'),
            Some('r') => out.push('\r'),
            Some('t') => out.push('\t'),
            Some('u') => {
                let hex: String = chars.by_ref().take(4).collect();
                if hex.len() != 4 {
                    return Err(HospitalError::StorageError(
                        "Invalid unicode escape in JSON string.".to_string(),
                    ));
                }
                let code = u32::from_str_radix(&hex, 16)
                    .map_err(|e| HospitalError::StorageError(e.to_string()))?;
                let c = char::from_u32(code).ok_or_else(|| {
                    HospitalError::StorageError("Invalid unicode code point.".to_string())
                })?;
                out.push(c);
            }
            _ => {
                return Err(HospitalError::StorageError(
                    "Invalid escape sequence in JSON string.".to_string(),
                ));
            }
        }
    }
    Ok(out)
}
