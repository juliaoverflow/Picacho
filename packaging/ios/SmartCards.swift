// OpenPGP cards and PIV keys plugged into the USB-C port, for Rust
// (src/ios/cards.rs): CryptoTokenKit's smart card slots, each key's card
// opened in a session of its own, moving APDUs. The slot manager needs the
// com.apple.security.smartcard entitlement, a managed one Apple grants on
// request (scripts/bundle-ios.sh's PICACHO_IOS_SMARTCARD); without it
// `TKSmartCardSlotManager.default` is nil and no slot is listed. Keys held to the iPhone go through
// SecurityKeys.swift's Core NFC session.
//
// Rust calls in from its own thread and waits: each reply is waited for here.

import CryptoTokenKit
import Foundation

final class PicachoSmartCards: @unchecked Sendable {
    static let shared = PicachoSmartCards()

    private let lock = NSLock()
    private var cards: [Int64: TKSmartCard] = [:]
    private var next: Int64 = 1

    /// How long one exchange with a key may take (a touch included).
    private static let exchange: TimeInterval = 30

    /// The slots holding a card now.
    func slots() -> [String] {
        guard let manager = TKSmartCardSlotManager.default else { return [] }
        return manager.slotNames.filter { name in
            slot(named: name, manager: manager)?.state == .validCard
        }
    }

    private func slot(named name: String, manager: TKSmartCardSlotManager) -> TKSmartCardSlot? {
        let done = DispatchSemaphore(value: 0)
        let found = Reply<TKSmartCardSlot>()
        manager.getSlot(withName: name) { slot in
            if let slot { found.set(slot) }
            done.signal()
        }
        guard done.wait(timeout: .now() + 5) == .success else { return nil }
        return found.get()
    }

    /// Opens the card in `name`: a handle (from 1), or 0.
    func open(_ name: String) -> Int64 {
        guard let manager = TKSmartCardSlotManager.default,
            let slot = slot(named: name, manager: manager),
            slot.state == .validCard,
            let card = slot.makeSmartCard()
        else {
            return 0
        }
        let began = DispatchSemaphore(value: 0)
        let ok = Reply<Bool>()
        card.beginSession { success, _ in
            ok.set(success)
            began.signal()
        }
        guard began.wait(timeout: .now() + 10) == .success, ok.get() == true else {
            return 0
        }
        return lock.withLock {
            let id = next
            next += 1
            cards[id] = card
            return id
        }
    }

    /// Sends `apdu` and returns the answer with its status word.
    func transmit(_ id: Int64, _ apdu: Data) -> Data? {
        guard let card = lock.withLock({ cards[id] }) else { return nil }
        let done = DispatchSemaphore(value: 0)
        let answer = Reply<Data>()
        card.transmit(apdu) { reply, error in
            if error == nil, let reply { answer.set(reply) }
            done.signal()
        }
        guard done.wait(timeout: .now() + Self.exchange) == .success else { return nil }
        return answer.get()
    }

    func close(_ id: Int64) {
        lock.withLock { cards.removeValue(forKey: id) }?.endSession()
    }

    /// What a reply hands to the waiting thread.
    private final class Reply<T>: @unchecked Sendable {
        private let lock = NSLock()
        private var value: T?
        func set(_ value: T) {
            lock.withLock { self.value = value }
        }
        func get() -> T? {
            lock.withLock { value }
        }
    }
}

/// Whether keys can be plugged in: the slot manager is there, which it
/// isn't in a build signed without the smart card entitlement.
@_cdecl("picacho_ios_cards_available")
public func picachoIosCardsAvailable() -> Bool {
    TKSmartCardSlotManager.default != nil
}

/// The slots with a card, their names each ending in a newline; the bytes
/// written to `out` (at most `cap`), or -1 if they don't fit.
@_cdecl("picacho_ios_cards_slots")
public func picachoIosCardsSlots(_ out: UnsafeMutablePointer<UInt8>?, _ cap: Int) -> Int {
    let names = PicachoSmartCards.shared.slots().map { $0 + "\n" }.joined()
    let bytes = Array(names.utf8)
    guard let out, bytes.count <= cap else { return -1 }
    bytes.withUnsafeBufferPointer { buffer in
        if let base = buffer.baseAddress { out.update(from: base, count: bytes.count) }
    }
    return bytes.count
}

@_cdecl("picacho_ios_cards_open")
public func picachoIosCardsOpen(_ name: UnsafePointer<UInt8>?, _ len: Int) -> Int64 {
    PicachoSmartCards.shared.open(picachoString(name, len))
}

/// Sends an APDU and writes the answer (data, SW1, SW2) to `out`; its
/// length, or -1 if the key is gone or the answer doesn't fit.
@_cdecl("picacho_ios_cards_transmit")
public func picachoIosCardsTransmit(
    _ id: Int64, _ apdu: UnsafePointer<UInt8>?, _ len: Int,
    _ out: UnsafeMutablePointer<UInt8>?, _ cap: Int
) -> Int {
    guard let apdu, let out, len > 0,
        let answer = PicachoSmartCards.shared.transmit(id, Data(bytes: apdu, count: len)),
        answer.count >= 2, answer.count <= cap
    else {
        return -1
    }
    answer.copyBytes(to: out, count: answer.count)
    return answer.count
}

@_cdecl("picacho_ios_cards_close")
public func picachoIosCardsClose(_ id: Int64) {
    PicachoSmartCards.shared.close(id)
}
