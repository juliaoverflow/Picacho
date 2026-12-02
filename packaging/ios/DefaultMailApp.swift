// Picacho as the default mail app. iOS (18.2 and later; 17.4 and later in
// the EU) lists Picacho under Settings → Apps → Default Apps → Email, and
// in Picacho's own page in Settings (Default Mail App), because it has the
// mail client entitlement (Picacho.entitlements) and takes `mailto:` links
// (Info.plist). Apps can't make themselves the default: Settings → General
// → Default Email App (src/display/tools.rs) opens Picacho's page in the
// Settings app, where the person chooses.

import UIKit

/// Opens Picacho's page in the Settings app. From any thread.
@_cdecl("picacho_ios_open_app_settings")
public func picachoIosOpenAppSettings() {
    DispatchQueue.main.async {
        guard let url = URL(string: UIApplication.openSettingsURLString) else { return }
        UIApplication.shared.open(url)
    }
}
