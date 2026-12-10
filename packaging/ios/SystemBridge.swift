// The iPhone's own apps, the app's side (src/manage/ios_bridge.rs has the
// rest): copies of the collections chosen in Settings → Connected Apps in
// Calendar and Reminders ("On My iPhone") and in Contacts (a group of the
// contacts kept on the iPhone), both ways; and the Contact Provider
// extension turned on or off, and asked to read again.
//
// A pass runs on a queue of its own: at launch, when Rust says Picacho's
// items or the settings changed (`picacho_ios_bridge_changed`), when
// EventKit's or Contacts' store changed, and after a background refresh.
// For each collection it lists what iOS holds with a fingerprint each,
// hands Rust the fields of those it asks for, then writes what Rust
// answers and says what came of it.

import Contacts
// iOS 18 and later (weakly linked: project.yml); used only where available.
import ContactProvider
import EventKit
import Foundation
import UIKit

final class PicachoSystemBridge: @unchecked Sendable {
    static let shared = PicachoSystemBridge()

    private let queue = DispatchQueue(label: "tech.pinal.picacho.system-bridge", qos: .utility)
    private let events = EKEventStore()
    private let contacts = CNContactStore()
    /// Only touched on `queue`.
    private var waiting = false
    private var signal = false
    private var observing = false
    /// The person dismissed the prompt to turn the extension on: not asked
    /// again until a collection is chosen for Contacts anew.
    private var providerDenied = false
    private var providerWanted = false
    /// Whether Picacho turned the extension's domain on (UserDefaults):
    /// the manager, which registers the domain, is made only then.
    private static let providerKey = "PicachoContactProviderOn"

    /// The years around today whose events are read: EventKit lists events
    /// only by dates, at most four years at once, so in spans (`chunk`).
    private static let yearsBack = 5
    private static let yearsAhead = 10
    private static let chunk: TimeInterval = (4 * 365 - 1) * 86_400
    /// Passes in a row while Rust has more to write.
    private static let mostRounds = 20

    /// Starts watching iOS's stores, and runs a first pass.
    func start() {
        queue.async { [self] in
            guard !observing else { return }
            observing = true
            NotificationCenter.default.addObserver(
                forName: .EKEventStoreChanged, object: events, queue: nil
            ) { [weak self] _ in self?.soon() }
            NotificationCenter.default.addObserver(
                forName: .CNContactStoreDidChange, object: nil, queue: nil
            ) { [weak self] _ in self?.soon() }
        }
        soon(signal: true)
    }

    /// A pass in a moment; those asked for meanwhile make one.
    func soon(signal: Bool = false) {
        queue.async { [self] in
            self.signal = self.signal || signal
            guard !waiting else { return }
            waiting = true
            queue.asyncAfter(deadline: .now() + 2) { [self] in
                waiting = false
                let told = self.signal
                self.signal = false
                pass(signalProvider: told)
            }
        }
    }

    /// A pass now (a background refresh), then `done`.
    func passNow(_ done: @escaping () -> Void) {
        queue.async { [self] in
            pass(signalProvider: true)
            done()
        }
    }

    // MARK: Rust

    private func call(_ request: [String: Any]) -> [String: Any] {
        guard let data = try? JSONSerialization.data(withJSONObject: request) else { return [:] }
        let box = PicachoAnswerBox()
        let context = Unmanaged.passUnretained(box).toOpaque()
        data.withUnsafeBytes { raw in
            picacho_ios_bridge_call(raw.bindMemory(to: UInt8.self).baseAddress, raw.count, picachoAnswerInto, context)
        }
        if let error = box.value["error"] as? String {
            NSLog("Picacho: iPhone's apps: %@", error)
        }
        return box.value
    }

    // MARK: A pass

    private func pass(signalProvider: Bool) {
        _ = call(["op": "state", "state": state()])
        let plan = call(["op": "plan"])
        for drop in plan["drop"] as? [[String: Any]] ?? [] {
            if dropCopy(drop), let id = drop["collection"] as? String {
                _ = call(["op": "dropped", "collection": id])
            }
        }
        provider(on: plan["provider"] as? Bool ?? false, signal: signalProvider)
        for collection in plan["collections"] as? [[String: Any]] ?? [] {
            switch collection["target"] as? String {
            case "calendar": syncCalendar(collection, .event)
            case "reminders": syncCalendar(collection, .reminder)
            case "contacts_copy": syncContacts(collection)
            default: break
            }
        }
        // What iOS allows may have changed with the prompts.
        _ = call(["op": "state", "state": state()])
    }

    /// What iOS allows, for Settings.
    private func state() -> [String: Any] {
        var denied: [String] = []
        let eventAccess = EKEventStore.authorizationStatus(for: .event)
        let reminderAccess = EKEventStore.authorizationStatus(for: .reminder)
        if [.denied, .restricted, .writeOnly].contains(eventAccess) { denied.append("calendars") }
        if [.denied, .restricted, .writeOnly].contains(reminderAccess) { denied.append("reminders") }
        let contactAccess = CNContactStore.authorizationStatus(for: .contacts)
        if contactAccess == .denied || contactAccess == .restricted { denied.append("contacts") }
        if providerDenied { denied.append("provider") }
        // Before access is given, iOS tells nothing of its stores: offered,
        // and checked once it's asked for.
        let local = events.sources.first { $0.sourceType == .local }
        let iCloudReminders = events.sources.contains {
            $0.sourceType == .calDAV && $0.title == "iCloud" && !$0.calendars(for: .reminder).isEmpty
        }
        var provider = false
        if #available(iOS 18.0, *) {
            provider = true
        }
        return [
            "provider": provider,
            "localContacts": contactAccess == .notDetermined || localContainer() != nil,
            "localCalendars": eventAccess == .notDetermined || local != nil,
            "localReminders": reminderAccess == .notDetermined || (local != nil && !iCloudReminders),
            "denied": denied,
        ]
    }

    private func authorized(_ entity: EKEntityType) -> Bool {
        let status = EKEventStore.authorizationStatus(for: entity)
        if status == .fullAccess { return true }
        guard status == .notDetermined else { return false }
        let asked = DispatchSemaphore(value: 0)
        var granted = false
        let answer: EKEventStoreRequestAccessCompletionHandler = { ok, _ in
            granted = ok
            asked.signal()
        }
        if entity == .event {
            events.requestFullAccessToEvents(completion: answer)
        } else {
            events.requestFullAccessToReminders(completion: answer)
        }
        _ = asked.wait(timeout: .now() + 120)
        if granted { events.refreshSourcesIfNecessary() }
        return granted
    }

    private func contactsAuthorized() -> Bool {
        switch CNContactStore.authorizationStatus(for: .contacts) {
        case .authorized: return true
        case .notDetermined:
            let asked = DispatchSemaphore(value: 0)
            var granted = false
            contacts.requestAccess(for: .contacts) { ok, _ in
                granted = ok
                asked.signal()
            }
            _ = asked.wait(timeout: .now() + 120)
            return granted
        case .denied, .restricted: return false
        @unknown default: return true
        }
    }

    // MARK: The Contact Provider extension

    private func provider(on: Bool, signal: Bool) {
        guard #available(iOS 18.0, *) else { return }
        if on && !providerWanted {
            providerDenied = false
        }
        providerWanted = on
        let defaults = UserDefaults.standard
        let turnedOn = defaults.bool(forKey: Self.providerKey)
        guard on ? !providerDenied : turnedOn else { return }
        guard let manager = try? ContactProviderManager() else { return }
        let done = DispatchSemaphore(value: 0)
        Task.detached { [self] in
            defer { done.signal() }
            do {
                if on {
                    if !manager.isEnabled {
                        try await manager.enable()
                    }
                    defaults.set(true, forKey: Self.providerKey)
                    if signal || !turnedOn {
                        try await manager.signalEnumerator(for: .rootContainer)
                    }
                } else {
                    if manager.isEnabled {
                        // Its contacts go from Contacts with it.
                        try await manager.signalEnumerator(for: .rootContainer)
                        try await manager.disable()
                    }
                    defaults.set(false, forKey: Self.providerKey)
                }
            } catch ContactProviderError.deniedByUser {
                providerDenied = true
            } catch {
                NSLog("Picacho: Contacts' list of Picacho's contacts: %@", error.localizedDescription)
            }
        }
        _ = done.wait(timeout: .now() + 120)
    }

    // MARK: Calendar and Reminders

    private func localSource() -> EKSource? {
        events.sources.first { $0.sourceType == .local }
    }

    /// The calendar or list holding collection `c`'s copy: the one made
    /// before, else a new one "On My iPhone", named and coloured as `c`.
    private func copyCalendar(for c: [String: Any], _ entity: EKEntityType) -> EKCalendar? {
        let title = c["title"] as? String ?? "Picacho"
        let color = picachoColor(c["color"] as? String ?? "")
        if let id = c["container"] as? String, !id.isEmpty {
            guard let found = events.calendar(withIdentifier: id),
                  found.allowedEntityTypes.contains(entity == .event ? .event : .reminder)
            else {
                // Deleted in Calendar or Reminders: the collection isn't
                // shown there any longer, and nothing leaves its account.
                gone(c)
                return nil
            }
            if found.title != title {
                found.title = title
                if let color { found.cgColor = color }
                try? events.saveCalendar(found, commit: true)
            }
            return found
        }
        guard let source = localSource() else { return nil }
        let made = EKCalendar(for: entity, eventStore: events)
        made.title = title
        made.source = source
        if let color { made.cgColor = color }
        do {
            try events.saveCalendar(made, commit: true)
            return made
        } catch {
            NSLog("Picacho: couldn't make a calendar for %@: %@", title, error.localizedDescription)
            return nil
        }
    }

    private func syncCalendar(_ c: [String: Any], _ entity: EKEntityType) {
        guard let id = c["id"] as? String, authorized(entity), let calendar = copyCalendar(for: c, entity) else { return }
        var known = c["ids"] as? [String] ?? []
        for _ in 0..<Self.mostRounds {
            let held = entity == .event ? heldEvents(calendar, known: known) : heldReminders(calendar)
            var request: [String: Any] = [
                "op": "sync", "collection": id, "container": calendar.calendarIdentifier,
                "items": held.map { ["id": $0.key, "fp": picachoFingerprint($0.value)] },
            ]
            var answer = call(request)
            if let want = answer["want"] as? [String] {
                let wanted = Set(want)
                request["items"] = held.map { key, fields -> [String: Any] in
                    var item: [String: Any] = ["id": key, "fp": picachoFingerprint(fields)]
                    if wanted.contains(key) { item["fields"] = fields }
                    return item
                }
                answer = call(request)
            }
            guard answer["error"] == nil else { return }
            var made: [(id: String, name: Any, etag: Any)] = []
            var removed: [String] = []
            for w in answer["writes"] as? [[String: Any]] ?? [] {
                guard let fields = w["fields"] as? [String: Any] else { continue }
                let written = entity == .event
                    ? writeEvent(w["id"] as? String, fields, calendar)
                    : writeReminder(w["id"] as? String, fields, calendar)
                if let written {
                    made.append((written, w["name"] ?? "", w["etag"] ?? ""))
                }
            }
            for gone in answer["removes"] as? [String] ?? [] {
                if let item = events.calendarItem(withIdentifier: gone) {
                    do {
                        if let event = item as? EKEvent {
                            try events.remove(event, span: .futureEvents, commit: false)
                        } else if let reminder = item as? EKReminder {
                            try events.remove(reminder, commit: false)
                        }
                    } catch {
                        NSLog("Picacho: couldn't remove an item: %@", error.localizedDescription)
                        continue
                    }
                }
                removed.append(gone)
            }
            try? events.commit()
            known = Array(Set(known).subtracting(removed).union(made.map { $0.id }))
            if !made.isEmpty || !removed.isEmpty {
                // Read back all at once: the fingerprints of what iOS made
                // of each.
                let back = entity == .event ? heldEvents(calendar, known: known) : heldReminders(calendar)
                let written: [[String: Any]] = made.map {
                    ["id": $0.id, "name": $0.name, "etag": $0.etag,
                     "fp": back[$0.id].map(picachoFingerprint) ?? ""]
                }
                _ = call(["op": "written", "collection": id, "written": written, "removed": removed])
            }
            guard answer["more"] as? Bool == true else { return }
        }
    }

    /// The events of `calendar` from `start` to `end`, in spans EventKit
    /// takes, each occurrence once.
    private func occurrencesIn(_ calendar: EKCalendar, from start: Date, to end: Date) -> [EKEvent] {
        var out: [EKEvent] = []
        var seen = Set<String>()
        var from = start
        while from < end {
            let to = min(from.addingTimeInterval(Self.chunk), end)
            for e in events.events(matching: events.predicateForEvents(withStart: from, end: to, calendars: [calendar])) {
                let key = "\(e.calendarItemIdentifier)|\(e.occurrenceDate.timeIntervalSince1970)"
                if seen.insert(key).inserted {
                    out.append(e)
                }
            }
            from = to
        }
        return out
    }

    /// The years events are read in.
    private func span() -> (Date, Date) {
        let now = Date()
        let calendar = Calendar.current
        return (calendar.date(byAdding: .year, value: -Self.yearsBack, to: now) ?? now,
                calendar.date(byAdding: .year, value: Self.yearsAhead, to: now) ?? now)
    }

    /// Where a repeating event's occurrences are listed for Picacho to tell
    /// those removed: from the first of the month a year ago, for 47
    /// months, so it moves once a month rather than every day.
    private func occurrenceWindow() -> (Date, Date) {
        let calendar = Calendar.current
        let now = Date()
        let month = calendar.date(from: calendar.dateComponents([.year, .month], from: now)) ?? now
        let start = calendar.date(byAdding: .month, value: -12, to: month) ?? month
        return (start, calendar.date(byAdding: .month, value: 47, to: start) ?? now)
    }

    /// The events of `calendar`, by identifier: those with occurrences in
    /// the years read, and those Picacho copied (`known`) outside them.
    private func heldEvents(_ calendar: EKCalendar, known: [String]) -> [String: [String: Any]] {
        let (from, to) = span()
        let found = occurrencesIn(calendar, from: from, to: to)
        var byId: [String: [EKEvent]] = [:]
        for e in found {
            byId[e.calendarItemIdentifier, default: []].append(e)
        }
        for id in known where byId[id] == nil {
            if let e = events.calendarItem(withIdentifier: id) as? EKEvent, e.calendar?.calendarIdentifier == calendar.calendarIdentifier {
                byId[id] = []
            }
        }
        let window = occurrenceWindow()
        var out: [String: [String: Any]] = [:]
        for (id, occurrences) in byId {
            if let fields = eventFields(id: id, occurrences: occurrences, window: window) {
                out[id] = fields
            }
        }
        return out
    }

    /// Event `id` as Picacho's bridge describes it, from its series and the
    /// `occurrences` read of it.
    private func eventFields(id: String, occurrences: [EKEvent], window: (Date, Date)) -> [String: Any]? {
        guard let e = events.calendarItem(withIdentifier: id) as? EKEvent else { return nil }
        let allDay = e.isAllDay
        let exceptions: [[String: Any]] = occurrences
            .filter(\.isDetached)
            .sorted { $0.occurrenceDate < $1.occurrenceDate }
            .map { d in
                [
                    "occurrence": PicachoTime.ms(d.occurrenceDate, allDay: allDay),
                    "title": d.title ?? "", "notes": d.notes ?? "", "location": d.location ?? "",
                    "start": PicachoTime.ms(d.startDate, allDay: d.isAllDay),
                    "end": PicachoTime.endMs(d.endDate, allDay: d.isAllDay),
                    "allDay": d.isAllDay,
                ]
            }
        var fields: [String: Any] = [
            "title": e.title ?? "",
            "notes": e.notes ?? "",
            "location": e.location ?? "",
            "url": e.url?.absoluteString ?? "",
            "start": PicachoTime.ms(e.startDate, allDay: allDay),
            "end": PicachoTime.endMs(e.endDate, allDay: allDay),
            "allDay": allDay,
            "tz": allDay ? "UTC" : PicachoTime.zone(e.timeZone),
            "alarms": (e.alarms ?? []).compactMap { a -> Int? in
                guard a.absoluteDate == nil, a.relativeOffset <= 0 else { return nil }
                return Int((-a.relativeOffset / 60).rounded())
            }.sorted(),
            "rule": PicachoRule.describe(e.recurrenceRules?.first, allDay: allDay) ?? NSNull(),
            "exceptions": exceptions,
        ]
        if e.hasRecurrenceRules {
            // Occurrences removed here are told by their absence.
            fields["occurrences"] = occurrences
                .filter { $0.occurrenceDate >= window.0 && $0.occurrenceDate < window.1 }
                .map { PicachoTime.ms($0.occurrenceDate, allDay: allDay) }
                .sorted()
            fields["occurrenceWindow"] = [
                "start": PicachoTime.ms(window.0, allDay: false),
                "end": PicachoTime.ms(window.1, allDay: false),
            ]
        }
        return fields
    }

    /// Writes an event; its identifier, or nil if it couldn't be.
    private func writeEvent(_ id: String?, _ f: [String: Any], _ calendar: EKCalendar) -> String? {
        let allDay = f["allDay"] as? Bool ?? false
        let rule = PicachoRule.make(f["rule"] as? [String: Any], allDay: allDay)
        var event = EKEvent(eventStore: events)
        if let id, let kept = events.calendarItem(withIdentifier: id) as? EKEvent,
           kept.calendar?.calendarIdentifier == calendar.calendarIdentifier
        {
            if !kept.hasRecurrenceRules && rule == nil {
                event = kept
            } else if sameSeries(kept, f, calendar) {
                // The same times and rule: changed in place, keeping its
                // identifier; its occurrences are brought to Picacho's below.
                event = kept
            } else {
                // Made again, so its changed and removed occurrences are
                // Picacho's alone.
                try? events.remove(kept, span: .futureEvents, commit: true)
            }
        }
        event.calendar = calendar
        event.title = f["title"] as? String ?? ""
        event.notes = (f["notes"] as? String).flatMap { $0.isEmpty ? nil : $0 }
        event.location = (f["location"] as? String).flatMap { $0.isEmpty ? nil : $0 }
        event.url = (f["url"] as? String).flatMap { $0.isEmpty ? nil : URL(string: $0) }
        event.isAllDay = allDay
        event.timeZone = allDay ? nil : PicachoTime.zone(f["tz"] as? String ?? "")
        let start = PicachoTime.date(f["start"], allDay: allDay) ?? Date()
        event.startDate = start
        event.endDate = PicachoTime.endDate(f["end"], allDay: allDay).map { max($0, start) } ?? start
        event.alarms = (f["alarms"] as? [Int] ?? []).prefix(10).map { EKAlarm(relativeOffset: TimeInterval(-$0 * 60)) }
        event.recurrenceRules = rule.map { [$0] }
        do {
            try events.save(event, span: .futureEvents, commit: true)
        } catch {
            NSLog("Picacho: couldn't write an event: %@", error.localizedDescription)
            return nil
        }
        let made = event.calendarItemIdentifier
        guard rule != nil else { return made }
        let removed = (f["exdates"] as? [Any] ?? []).compactMap { PicachoTime.date($0, allDay: allDay) }
        let changed = f["exceptions"] as? [[String: Any]] ?? []
        for when in removed {
            if let o = occurrence(made, at: when, calendar) {
                try? events.remove(o, span: .thisEvent, commit: false)
            }
        }
        for x in changed {
            guard let when = PicachoTime.date(x["occurrence"], allDay: allDay), let o = occurrence(made, at: when, calendar) else { continue }
            let xAllDay = x["allDay"] as? Bool ?? allDay
            o.title = x["title"] as? String ?? o.title
            o.notes = (x["notes"] as? String).flatMap { $0.isEmpty ? nil : $0 }
            o.location = (x["location"] as? String).flatMap { $0.isEmpty ? nil : $0 }
            o.isAllDay = xAllDay
            if let s = PicachoTime.date(x["start"], allDay: xAllDay) {
                o.startDate = s
                o.endDate = PicachoTime.endDate(x["end"], allDay: xAllDay).map { max($0, s) } ?? s
            }
            try? events.save(o, span: .thisEvent, commit: false)
        }
        try? events.commit()
        return made
    }

    /// Whether repeating event `kept` has the times and rule of `f`, and
    /// no occurrence changed on its own that Picacho's lacks (EventKit can't
    /// undo one): then it's changed in place.
    private func sameSeries(_ kept: EKEvent, _ f: [String: Any], _ calendar: EKCalendar) -> Bool {
        let allDay = f["allDay"] as? Bool ?? false
        guard kept.hasRecurrenceRules, kept.isAllDay == allDay,
              let rule = f["rule"] as? [String: Any],
              let keptRule = PicachoRule.describe(kept.recurrenceRules?.first, allDay: allDay),
              NSDictionary(dictionary: keptRule).isEqual(to: rule),
              (f["start"] as? NSNumber)?.int64Value == PicachoTime.ms(kept.startDate, allDay: allDay),
              (f["end"] as? NSNumber)?.int64Value == PicachoTime.endMs(kept.endDate, allDay: allDay),
              allDay || PicachoTime.zone(kept.timeZone) == (f["tz"] as? String ?? "")
        else { return false }
        let picachos = Set((f["exceptions"] as? [[String: Any]] ?? []).compactMap { ($0["occurrence"] as? NSNumber)?.int64Value })
        let (from, to) = span()
        return occurrencesIn(calendar, from: from, to: to)
            .filter { $0.calendarItemIdentifier == kept.calendarItemIdentifier && $0.isDetached }
            .allSatisfy { picachos.contains(PicachoTime.ms($0.occurrenceDate, allDay: allDay)) }
    }

    /// The occurrence of series `id` that falls at `when`.
    private func occurrence(_ id: String, at when: Date, _ calendar: EKCalendar) -> EKEvent? {
        let near = events.predicateForEvents(
            withStart: when.addingTimeInterval(-86_400), end: when.addingTimeInterval(2 * 86_400), calendars: [calendar])
        return events.events(matching: near).first {
            $0.calendarItemIdentifier == id && abs($0.occurrenceDate.timeIntervalSince(when)) < 1
        }
    }

    private func heldReminders(_ calendar: EKCalendar) -> [String: [String: Any]] {
        let done = DispatchSemaphore(value: 0)
        var found: [EKReminder] = []
        _ = events.fetchReminders(matching: events.predicateForReminders(in: [calendar])) { reminders in
            found = reminders ?? []
            done.signal()
        }
        _ = done.wait(timeout: .now() + 60)
        var out: [String: [String: Any]] = [:]
        for r in found {
            out[r.calendarItemIdentifier] = reminderFields(r)
        }
        return out
    }

    private func reminderFields(id: String) -> [String: Any]? {
        (events.calendarItem(withIdentifier: id) as? EKReminder).map(reminderFields)
    }

    private func reminderFields(_ r: EKReminder) -> [String: Any] {
        let due = r.dueDateComponents
        let allDay = due != nil && due?.hour == nil
        var dueMs: Any = NSNull()
        if let due {
            if allDay, let y = due.year, let m = due.month, let d = due.day {
                dueMs = PicachoTime.utcMidnight(y, m, d)
            } else if let date = (due.calendar ?? Calendar.current).date(from: due) {
                dueMs = PicachoTime.ms(date, allDay: false)
            }
        }
        return [
            "title": r.title ?? "",
            "notes": r.notes ?? "",
            "location": r.location ?? "",
            "url": r.url?.absoluteString ?? "",
            "due": dueMs,
            "allDay": allDay,
            "tz": allDay ? "UTC" : PicachoTime.zone(due?.timeZone),
            "priority": r.priority,
            "completed": r.isCompleted,
            "completedAt": r.completionDate.map { PicachoTime.ms($0, allDay: false) } ?? NSNull(),
            "rule": PicachoRule.describe(r.recurrenceRules?.first, allDay: allDay) ?? NSNull(),
        ]
    }

    private func writeReminder(_ id: String?, _ f: [String: Any], _ calendar: EKCalendar) -> String? {
        var reminder = EKReminder(eventStore: events)
        if let id, let kept = events.calendarItem(withIdentifier: id) as? EKReminder,
           kept.calendar?.calendarIdentifier == calendar.calendarIdentifier
        {
            reminder = kept
        }
        reminder.calendar = calendar
        reminder.title = f["title"] as? String ?? ""
        reminder.notes = (f["notes"] as? String).flatMap { $0.isEmpty ? nil : $0 }
        reminder.location = (f["location"] as? String).flatMap { $0.isEmpty ? nil : $0 }
        reminder.url = (f["url"] as? String).flatMap { $0.isEmpty ? nil : URL(string: $0) }
        let allDay = f["allDay"] as? Bool ?? false
        if let due = PicachoTime.date(f["due"], allDay: allDay) {
            var parts: Set<Calendar.Component> = [.year, .month, .day]
            if !allDay { parts.formUnion([.hour, .minute]) }
            var calendarForDue = Calendar(identifier: .gregorian)
            let zone = allDay ? nil : PicachoTime.zone(f["tz"] as? String ?? "")
            calendarForDue.timeZone = zone ?? .current
            var components = calendarForDue.dateComponents(parts, from: due)
            components.calendar = calendarForDue
            if !allDay { components.timeZone = zone }
            reminder.dueDateComponents = components
        } else {
            reminder.dueDateComponents = nil
        }
        reminder.priority = min(max(f["priority"] as? Int ?? 0, 0), 9)
        let completed = f["completed"] as? Bool ?? false
        reminder.isCompleted = completed
        if completed, let at = PicachoTime.date(f["completedAt"], allDay: false) {
            reminder.completionDate = at
        }
        reminder.recurrenceRules = PicachoRule.make(f["rule"] as? [String: Any], allDay: allDay).map { [$0] }
        do {
            try events.save(reminder, commit: true)
            return reminder.calendarItemIdentifier
        } catch {
            NSLog("Picacho: couldn't write a reminder: %@", error.localizedDescription)
            return nil
        }
    }

    // MARK: Contacts

    /// The contacts kept on this iPhone (not iCloud's or an account's).
    private func localContainer() -> CNContainer? {
        guard CNContactStore.authorizationStatus(for: .contacts) == .authorized else { return nil }
        return (try? contacts.containers(matching: nil))?.first { $0.type == .local }
    }

    private func copyGroup(for c: [String: Any], in container: CNContainer) -> CNGroup? {
        let title = c["title"] as? String ?? "Picacho"
        if let id = c["container"] as? String, !id.isEmpty {
            guard let found = (try? contacts.groups(matching: CNGroup.predicateForGroups(withIdentifiers: [id])))?.first
            else {
                // Deleted in Contacts (its contacts stay there, and in the
                // account): the address book isn't copied any longer.
                gone(c)
                return nil
            }
            if found.name != title, let renamed = found.mutableCopy() as? CNMutableGroup {
                renamed.name = title
                let save = CNSaveRequest()
                save.update(renamed)
                try? contacts.execute(save)
            }
            return found
        }
        let made = CNMutableGroup()
        made.name = title
        let save = CNSaveRequest()
        save.add(made, toContainerWithIdentifier: container.identifier)
        do {
            try contacts.execute(save)
            return made
        } catch {
            NSLog("Picacho: couldn't make a group for %@: %@", title, error.localizedDescription)
            return nil
        }
    }

    private func members(of group: CNGroup) -> [String: CNContact] {
        let request = CNContactFetchRequest(keysToFetch: PicachoContactFields.keys)
        request.predicate = CNContact.predicateForContactsInGroup(withIdentifier: group.identifier)
        request.unifyResults = false
        var out: [String: CNContact] = [:]
        try? contacts.enumerateContacts(with: request) { c, _ in out[c.identifier] = c }
        return out
    }

    private func contact(_ id: String) -> CNContact? {
        let request = CNContactFetchRequest(keysToFetch: PicachoContactFields.keys)
        request.predicate = CNContact.predicateForContacts(withIdentifiers: [id])
        request.unifyResults = false
        var found: CNContact?
        try? contacts.enumerateContacts(with: request) { c, stop in
            found = c
            stop.pointee = true
        }
        return found
    }

    private func gone(_ c: [String: Any]) {
        if let id = c["id"] as? String {
            _ = call(["op": "container_gone", "collection": id])
        }
    }

    /// The group's contacts, and those copied before that left it without
    /// being deleted, put back in it: only deleting one removes it from
    /// the address book.
    private func heldContacts(in group: CNGroup, known: [String]) -> [String: CNContact] {
        var held = members(of: group)
        let strays = known.filter { held[$0] == nil }.compactMap(contact)
        if !strays.isEmpty {
            let save = CNSaveRequest()
            for c in strays {
                if let copy = c.mutableCopy() as? CNMutableContact {
                    save.addMember(copy, to: group)
                }
                held[c.identifier] = c
            }
            try? contacts.execute(save)
        }
        return held
    }

    private func syncContacts(_ c: [String: Any]) {
        guard let id = c["id"] as? String, contactsAuthorized(), let container = localContainer(),
              let group = copyGroup(for: c, in: container) else { return }
        var known = c["ids"] as? [String] ?? []
        for _ in 0..<Self.mostRounds {
            let held = heldContacts(in: group, known: known).mapValues(PicachoContactFields.describe)
            var request: [String: Any] = [
                "op": "sync", "collection": id, "container": group.identifier,
                "items": held.map { ["id": $0.key, "fp": picachoFingerprint($0.value)] },
            ]
            var answer = call(request)
            if let want = answer["want"] as? [String] {
                let wanted = Set(want)
                request["items"] = held.map { key, fields -> [String: Any] in
                    var item: [String: Any] = ["id": key, "fp": picachoFingerprint(fields)]
                    if wanted.contains(key) { item["fields"] = fields }
                    return item
                }
                answer = call(request)
            }
            guard answer["error"] == nil else { return }
            var written: [[String: Any]] = []
            var removed: [String] = []
            for w in answer["writes"] as? [[String: Any]] ?? [] {
                guard let fields = w["fields"] as? [String: Any] else { continue }
                let save = CNSaveRequest()
                let person: CNMutableContact
                if let kept = (w["id"] as? String).flatMap(contact), let copy = kept.mutableCopy() as? CNMutableContact {
                    person = copy
                    PicachoContactFields.fill(person, from: fields)
                    save.update(person)
                } else {
                    person = CNMutableContact()
                    PicachoContactFields.fill(person, from: fields)
                    save.add(person, toContainerWithIdentifier: container.identifier)
                    save.addMember(person, to: group)
                }
                do {
                    try contacts.execute(save)
                } catch {
                    NSLog("Picacho: couldn't write a contact: %@", error.localizedDescription)
                    continue
                }
                let back = contact(person.identifier).map(PicachoContactFields.describe)
                written.append([
                    "id": person.identifier, "name": w["name"] ?? "", "etag": w["etag"] ?? "",
                    "fp": back.map(picachoFingerprint) ?? "",
                ])
            }
            for gone in answer["removes"] as? [String] ?? [] {
                if let kept = contact(gone)?.mutableCopy() as? CNMutableContact {
                    let save = CNSaveRequest()
                    save.delete(kept)
                    do {
                        try contacts.execute(save)
                    } catch {
                        NSLog("Picacho: couldn't remove a contact: %@", error.localizedDescription)
                        continue
                    }
                }
                removed.append(gone)
            }
            if !written.isEmpty || !removed.isEmpty {
                _ = call(["op": "written", "collection": id, "written": written, "removed": removed])
            }
            known = Array(Set(known).subtracting(removed).union(written.compactMap { $0["id"] as? String }))
            guard answer["more"] as? Bool == true else { return }
        }
    }

    // MARK: Dropping a copy

    /// Removes a copy no longer chosen: its calendar or list with what's
    /// in it, or its contacts and group. True once it's gone.
    private func dropCopy(_ d: [String: Any]) -> Bool {
        let container = d["container"] as? String ?? ""
        let ids = d["ids"] as? [String] ?? []
        switch d["target"] as? String {
        case "calendar", "reminders":
            let entity: EKEntityType = d["target"] as? String == "calendar" ? .event : .reminder
            guard EKEventStore.authorizationStatus(for: entity) == .fullAccess else { return false }
            if let calendar = events.calendar(withIdentifier: container) {
                do {
                    try events.removeCalendar(calendar, commit: true)
                } catch {
                    NSLog("Picacho: couldn't remove a calendar: %@", error.localizedDescription)
                    return false
                }
            }
            return true
        case "contacts_copy":
            guard CNContactStore.authorizationStatus(for: .contacts) == .authorized else { return false }
            let save = CNSaveRequest()
            for id in ids {
                if let kept = contact(id)?.mutableCopy() as? CNMutableContact {
                    save.delete(kept)
                }
            }
            if !container.isEmpty,
               let group = (try? contacts.groups(matching: CNGroup.predicateForGroups(withIdentifiers: [container])))?.first,
               let doomed = group.mutableCopy() as? CNMutableGroup
            {
                save.delete(doomed)
            }
            do {
                try contacts.execute(save)
                return true
            } catch {
                NSLog("Picacho: couldn't remove copied contacts: %@", error.localizedDescription)
                return false
            }
        default:
            return true
        }
    }
}

/// Where a reply from Rust lands.
final class PicachoAnswerBox {
    var value: [String: Any] = [:]
}

/// The answer callback Rust calls before it returns: the JSON into the box
/// passed as context.
let picachoAnswerInto: @convention(c) (UnsafeMutableRawPointer?, UnsafePointer<UInt8>?, Int) -> Void = { context, ptr, len in
    guard let context, let ptr, len > 0 else { return }
    let box = Unmanaged<PicachoAnswerBox>.fromOpaque(context).takeUnretainedValue()
    box.value = (try? JSONSerialization.jsonObject(with: Data(bytes: ptr, count: len))) as? [String: Any] ?? [:]
}

/// Times as Picacho's bridge has them: milliseconds since the epoch; an
/// all-day one at midnight UTC of its date, which iOS holds at the date's
/// local midnight.
enum PicachoTime {
    static func utcMidnight(_ y: Int, _ m: Int, _ d: Int) -> Int64 {
        var utc = Calendar(identifier: .gregorian)
        utc.timeZone = TimeZone(identifier: "UTC")!
        let date = utc.date(from: DateComponents(year: y, month: m, day: d)) ?? Date(timeIntervalSince1970: 0)
        return Int64(date.timeIntervalSince1970) * 1000
    }

    static func ms(_ date: Date, allDay: Bool) -> Int64 {
        guard allDay else { return Int64(date.timeIntervalSince1970.rounded()) * 1000 }
        let d = Calendar.current.dateComponents([.year, .month, .day], from: date)
        return utcMidnight(d.year ?? 1970, d.month ?? 1, d.day ?? 1)
    }

    /// An all-day item's end, the day after its last (iOS gives the last
    /// day's end, or the next day's midnight).
    static func endMs(_ date: Date, allDay: Bool) -> Int64 {
        guard allDay else { return ms(date, allDay: false) }
        let last = Calendar.current.dateComponents([.year, .month, .day], from: date.addingTimeInterval(-1))
        return utcMidnight(last.year ?? 1970, last.month ?? 1, last.day ?? 1) + 86_400_000
    }

    static func date(_ v: Any?, allDay: Bool) -> Date? {
        guard let n = (v as? NSNumber)?.int64Value, n != 0 else { return nil }
        let utcDate = Date(timeIntervalSince1970: TimeInterval(n) / 1000)
        guard allDay else { return utcDate }
        var utc = Calendar(identifier: .gregorian)
        utc.timeZone = TimeZone(identifier: "UTC")!
        let d = utc.dateComponents([.year, .month, .day], from: utcDate)
        return Calendar.current.date(from: DateComponents(year: d.year, month: d.month, day: d.day))
    }

    static func endDate(_ v: Any?, allDay: Bool) -> Date? {
        guard let end = date(v, allDay: allDay) else { return nil }
        return allDay ? end.addingTimeInterval(-1) : end
    }

    static func zone(_ z: TimeZone?) -> String {
        guard let z else { return "" }
        return z.secondsFromGMT() == 0 && ["GMT", "UTC"].contains(z.identifier) ? "UTC" : z.identifier
    }

    static func zone(_ name: String) -> TimeZone? {
        name.isEmpty ? nil : TimeZone(identifier: name)
    }
}

/// Repeat rules as Picacho's bridge describes them (src/manage/ios_rows.rs).
enum PicachoRule {
    static func describe(_ r: EKRecurrenceRule?, allDay: Bool) -> [String: Any]? {
        guard let r else { return nil }
        if !(r.weeksOfTheYear ?? []).isEmpty || !(r.daysOfTheYear ?? []).isEmpty { return nil }
        let freq: String
        switch r.frequency {
        case .daily: freq = "daily"
        case .weekly: freq = "weekly"
        case .monthly: freq = "monthly"
        case .yearly: freq = "yearly"
        @unknown default: return nil
        }
        var until: Any = NSNull()
        if let end = r.recurrenceEnd?.endDate {
            until = PicachoTime.ms(end, allDay: allDay)
        }
        return [
            "freq": freq,
            "interval": r.interval,
            "count": r.recurrenceEnd?.occurrenceCount ?? 0,
            "until": until,
            "days": (r.daysOfTheWeek ?? []).map { ["day": $0.dayOfTheWeek.rawValue, "week": $0.weekNumber] },
            "monthDays": (r.daysOfTheMonth ?? []).map(\.intValue),
            "months": (r.monthsOfTheYear ?? []).map(\.intValue),
            "setPositions": (r.setPositions ?? []).map(\.intValue),
        ]
    }

    static func make(_ v: [String: Any]?, allDay: Bool) -> EKRecurrenceRule? {
        guard let v else { return nil }
        let frequency: EKRecurrenceFrequency
        switch v["freq"] as? String {
        case "daily": frequency = .daily
        case "weekly": frequency = .weekly
        case "monthly": frequency = .monthly
        case "yearly": frequency = .yearly
        default: return nil
        }
        let numbers = { (key: String) -> [NSNumber]? in
            let list = (v[key] as? [Int] ?? []).map { NSNumber(value: $0) }
            return list.isEmpty ? nil : list
        }
        let days = (v["days"] as? [[String: Any]] ?? []).compactMap { d -> EKRecurrenceDayOfWeek? in
            guard let raw = d["day"] as? Int, let day = EKWeekday(rawValue: raw) else { return nil }
            let week = d["week"] as? Int ?? 0
            return week == 0 ? EKRecurrenceDayOfWeek(day) : EKRecurrenceDayOfWeek(day, weekNumber: week)
        }
        var end: EKRecurrenceEnd?
        if let count = v["count"] as? Int, count > 0 {
            end = EKRecurrenceEnd(occurrenceCount: count)
        } else if let until = PicachoTime.date(v["until"], allDay: allDay) {
            end = EKRecurrenceEnd(end: until)
        }
        return EKRecurrenceRule(
            recurrenceWith: frequency,
            interval: max(1, v["interval"] as? Int ?? 1),
            daysOfTheWeek: days.isEmpty ? nil : days,
            daysOfTheMonth: numbers("monthDays"),
            monthsOfTheYear: numbers("months"),
            weeksOfTheYear: nil,
            daysOfTheYear: nil,
            setPositions: numbers("setPositions"),
            end: end)
    }
}

/// A collection's colour (`#rrggbb`) as a CGColor.
private func picachoColor(_ hex: String) -> CGColor? {
    let digits = hex.hasPrefix("#") ? String(hex.dropFirst()) : hex
    guard digits.count == 6, let value = UInt32(digits, radix: 16) else { return nil }
    return UIColor(
        red: CGFloat((value >> 16) & 0xFF) / 255,
        green: CGFloat((value >> 8) & 0xFF) / 255,
        blue: CGFloat(value & 0xFF) / 255,
        alpha: 1
    ).cgColor
}

/// Rust: the bridge's settings or Picacho's items changed.
@_cdecl("picacho_ios_bridge_changed")
public func picachoIosBridgeChanged() {
    PicachoSystemBridge.shared.soon(signal: true)
}
