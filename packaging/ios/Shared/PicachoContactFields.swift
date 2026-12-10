// A contact as Picacho's iOS bridge describes it (src/manage/ios_rows.rs):
// `given`, `family`, `org`, `title`, `emails`, `phones`, `addresses` (one
// line each), `birthday` (YYYY-MM-DD or --MM-DD), `nickname`, `note`,
// `photo` (base64). Shared by the app's copy in Contacts (SystemBridge.swift) and
// the Contact Provider extension.

import Contacts
import CryptoKit
import Foundation

enum PicachoContactFields {
    /// Whether this build may read and write Contacts' notes (Apple's
    /// contact notes entitlement: Info.plist's PicachoContactNotes). Reading
    /// the note without it fails the whole fetch.
    static let notes: Bool = {
        switch Bundle.main.infoDictionary?["PicachoContactNotes"] {
        case let on as Bool: return on
        case let on as String: return ["yes", "true", "1"].contains(on.lowercased())
        default: return false
        }
    }()

    /// What's read of a contact to describe it.
    static let keys: [CNKeyDescriptor] = ([
        CNContactGivenNameKey, CNContactFamilyNameKey, CNContactOrganizationNameKey,
        CNContactJobTitleKey, CNContactEmailAddressesKey, CNContactPhoneNumbersKey,
        CNContactPostalAddressesKey, CNContactBirthdayKey, CNContactNicknameKey,
        CNContactImageDataKey, CNContactImageDataAvailableKey,
    ] + (notes ? [CNContactNoteKey] : [])).map { $0 as CNKeyDescriptor }

    static func describe(_ c: CNContact) -> [String: Any] {
        var photo = ""
        if c.imageDataAvailable, let data = c.imageData {
            photo = data.base64EncodedString()
        }
        var fields: [String: Any] = [
            "given": c.givenName,
            "family": c.familyName,
            "org": c.organizationName,
            "title": c.jobTitle,
            "emails": c.emailAddresses.map { $0.value as String },
            "phones": c.phoneNumbers.map { $0.value.stringValue },
            "addresses": c.postalAddresses.map { line($0.value) },
            "birthday": birthday(c.birthday),
            "nickname": c.nickname,
            "photo": photo,
        ]
        if notes {
            fields["note"] = c.note
        }
        return fields
    }

    /// Fills `c` from `f`, keeping the labels of values that stay; its note
    /// too where `withNote` (a contact the Contact Provider extension
    /// lists, which goes into no store, needs no entitlement for it).
    static func fill(_ c: CNMutableContact, from f: [String: Any], withNote: Bool = notes) {
        let text = { (key: String) in f[key] as? String ?? "" }
        let list = { (key: String) in (f[key] as? [String] ?? []).filter { !$0.isEmpty } }
        c.givenName = text("given")
        c.familyName = text("family")
        c.organizationName = text("org")
        c.jobTitle = text("title")
        c.nickname = text("nickname")
        if withNote {
            c.note = text("note")
        }
        let emails = c.emailAddresses
        c.emailAddresses = list("emails").map { value -> CNLabeledValue<NSString> in
            let label = emails.first { ($0.value as String) == value }?.label ?? CNLabelOther
            return CNLabeledValue(label: label, value: value as NSString)
        }
        let phones = c.phoneNumbers
        c.phoneNumbers = list("phones").map { value -> CNLabeledValue<CNPhoneNumber> in
            let label = phones.first { $0.value.stringValue == value }?.label ?? CNLabelPhoneNumberMain
            return CNLabeledValue(label: label, value: CNPhoneNumber(stringValue: value))
        }
        let addresses = c.postalAddresses
        c.postalAddresses = list("addresses").map { value -> CNLabeledValue<CNPostalAddress> in
            if let kept = addresses.first(where: { line($0.value) == value }) {
                return kept
            }
            let address = CNMutablePostalAddress()
            address.street = value
            return CNLabeledValue(label: CNLabelOther, value: address.copy() as! CNPostalAddress)
        }
        c.birthday = birthday(text("birthday"))
        let photo = text("photo")
        c.imageData = photo.isEmpty ? nil : Data(base64Encoded: photo, options: .ignoreUnknownCharacters)
    }

    /// An address on one line, as Picacho keeps it.
    static func line(_ a: CNPostalAddress) -> String {
        [a.street, a.city, a.state, a.postalCode, a.country]
            .map { $0.replacingOccurrences(of: "\n", with: ", ").trimmingCharacters(in: .whitespaces) }
            .filter { !$0.isEmpty }
            .joined(separator: ", ")
    }

    static func birthday(_ d: DateComponents?) -> String {
        guard let d, let month = d.month, let day = d.day else { return "" }
        if let year = d.year, year != NSDateComponentUndefined {
            return String(format: "%04d-%02d-%02d", year, month, day)
        }
        return String(format: "--%02d-%02d", month, day)
    }

    static func birthday(_ s: String) -> DateComponents? {
        let parts = s.split(separator: "-", omittingEmptySubsequences: true).compactMap { Int($0) }
        var d = DateComponents()
        d.calendar = Calendar(identifier: .gregorian)
        switch (s.hasPrefix("--"), parts.count) {
        case (true, 2):
            d.month = parts[0]
            d.day = parts[1]
        case (false, 3):
            d.year = parts[0]
            d.month = parts[1]
            d.day = parts[2]
        default:
            return nil
        }
        return d
    }
}

/// A fingerprint of fields as iOS holds them: Picacho keeps it to tell an
/// item changed there from one that wasn't.
func picachoFingerprint(_ fields: [String: Any]) -> String {
    guard let data = try? JSONSerialization.data(withJSONObject: fields, options: [.sortedKeys]) else {
        return ""
    }
    return SHA256.hash(data: data).prefix(16).map { String(format: "%02x", $0) }.joined()
}
