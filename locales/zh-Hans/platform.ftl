# Picacho in Simplified Chinese: a community translation of locales/en/platform.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

android-keys-security-keys-cant-be-used-on = 这支手机无法使用安全密钥。
android-keys-sign-in-cancelled = 已取消登录。
android-keys-picacho-wasnt-allowed-to-use-the = 不允许 Picacho 使用安全密钥。请重新插入，并允许 Picacho 使用它。
android-keys-passkeys-cant-be-used-on-this = 这支手机无法使用密码密钥。
android-keys-using-a-passkey-was-cancelled = 已取消使用密码密钥。
android-keys-open-picacho-to-use-a-passkey = 请打开 Picacho 以使用密码密钥。
android-keys-no-passkey-for-this-proton-account = 找不到此 Proton 账号的密码密钥。请改用其他方式，或使用验证器应用程序中的验证码。
android-keys-passkeys-need-android-14-or-later = 这里的密码密钥需要 Android 14 或更新版本。请使用安全密钥，或验证器应用程序中的验证码。
android-keys-your-password-manager-didnt-let-picacho = 你的密码管理员不允许 Picacho 使用你的 Proton 密码密钥：它只允许已知的浏览器要求其他网站的密码密钥。请使用安全密钥，或验证器应用程序中的验证码。
android-keys-the-passkey-didnt-work = 密码密钥无法使用。
android-keys-the-passkey-didnt-work-2 = 密码密钥无法使用（{ $detail }）。
android-keys-the-passkeys-answer-couldnt-be-read = 无法读取密码密钥的回应。
android-keys-the-passkeys-answer-was-incomplete = 密码密钥的回应不完整。
android-saving-isnt-available-yet = 尚无法保存
android-couldnt-save-the-file = 无法保存文件
android-saved-file-couldnt-be-checked = 无法重新读取已保存的文件进行检查。
android-could-not-open-the-browser = 无法打开浏览器
android-proton-wants-to-check-that-its = Proton 想确认是你本人，但无法显示其验证画面。
android-sign-in-cancelled = 已取消登录。
android-unlock-picacho = 解锁 Picacho
android-use-passcode = 使用密码
android-the-fingerprint-or-face-prompt-couldnt = 无法显示指纹或脸部辨识提示。
android-this-phones-android-is-too-old = 这支手机的 Android 版本太旧，无法使用指纹或脸部解锁。
ios-keys-this-device-cant-read-security-keys = 这部设备无法读取安全密钥：它没有 NFC。请在其他设备上使用密码密钥，或使用验证器应用程序中的验证码。
ios-keys-that-isnt-a-security-key = 这不是安全密钥。请将你的安全密钥靠近 iPhone 的顶端。
ios-keys-hold-your-security-key-still = 请将安全密钥靠近 iPhone 顶端并保持不动。
ios-keys-sign-in-cancelled = 已取消登录。
ios-keys-no-security-key-was-found-hold = 找不到安全密钥。请将它平贴在 iPhone 的顶端，然后再试一次。
ios-keys-using-the-security-key-was-cancelled = 已取消使用安全密钥。
ios-proton-wants-to-check-that-its = Proton 想确认是你本人，但无法显示其验证画面。
ios-verify-that-its-you = 确认是你本人
ios-sign-in-cancelled = 已取消登录。
main-cannot-find-the-application-data-directory = 找不到应用程序数据目录
main-picacho-is-already-running-but-isnt = Picacho 已在运行，但没有回应。请结束它，然后重新打开 Picacho。
main-no-such-profile = 没有名为“{ $name }”的设置档。现有的设置档有：{ $profiles }。

cli-see-help = 运行“picacho help”可查看各个命令及其可用的参数。
cli-unknown-option = 这里没有“{ $option }”这个选项。
cli-needs-value = “{ $option }”后面需要一个值。
cli-not-a-number = “{ $value }”不是“{ $option }”可接受的数字。
cli-search-needs-words = 请说明要搜索什么。
cli-unexpected = “{ $command }”不接受“{ $argument }”。
cli-body-unreadable = 无法读取邮件正文：{ $error }
cli-body-too-long = 邮件正文超过了 Picacho 可接受的长度。
cli-not-a-file = “{ $path }”不是可以添加为附件的文件。
cli-no-answer = Picacho 没有及时回应。
cli-other-version = 正在运行的 Picacho 无法理解这个请求。请结束它，然后重新打开 Picacho。
cli-bad-request = Picacho 无法读取这个请求：{ $detail }
cli-busy = Picacho 正在处理其他请求。请稍后再试。
cli-unavailable = Picacho 现在无法执行这个操作。
cli-locked = Picacho 已锁定。请解锁后再试。
cli-lock-off = 应用程序锁定已关闭。请在设置 → 隐私权中打开。
cli-no-such-account = 没有“{ $account }”这个账户。
cli-needs-attention = 需要先在 Picacho 中处理，才能检查这个账户。
cli-throttled = 它的服务器要求 Picacho 稍后再检查。
cli-not-checked = Picacho 停止前未检查这个账户。
cli-scope = 设置 → 隐私权 → 这部电脑上的程序 不允许程序执行此操作。需要“{ $scope }”。
cli-scope-folder = 设置 → 隐私权 → 这部电脑上的程序 对程序保留了这个文件夹。
cli-policy = 你的组织的政策（{ $key }）不允许程序执行此操作。
cli-paused = 代理访问已在设置 → 隐私权中暂停。请关闭“暂停代理访问”，让程序可以向 Picacho 查询邮件。

cli-cancelled = 请求在完成前已被取消。
cli-no-such-message = 这里没有程序可以读取的邮件“{ $id }”。
cli-no-such-attachment = 这封邮件没有附件 { $part }。请运行“picacho attachment list”查看它的附件。
cli-not-downloaded = 这部电脑上没有此内容。请在 Picacho 中打开这封邮件以下载，然后再试一次。
cli-kept-in-memory = 这封邮件已加密或位于零访问邮箱中，因此 Picacho 绝不会把其内容交给程序。
cli-too-large = “{ $name }”超过了 Picacho 在此允许的大小。
cli-file-exists = “{ $path }”已存在。请使用 --overwrite 来替换。
cli-path-refused = Picacho 不允许程序使用“{ $path }”（{ $reason }）：链接、隐藏的文件和文件夹、系统的文件夹以及应用自己的数据都不开放给程序。
cli-see-command-help = 请运行“picacho help { $command }”查看它需要什么。
cli-unknown-format = 没有格式“{ $format }”。请使用 json、jsonl、markdown 或 plain。
cli-unknown-command = 没有命令“{ $command }”。
cli-input-source = “{ $value }”没有说明输入来自哪里。请用 - 表示标准输入，或用 @FILE 表示文件。
cli-stdin-twice = --input-json 和 --body-file 中只能有一个读取标准输入。
cli-bad-idempotency-key = 幂等键由 1 到 { $max } 个字母、数字、点、冒号、连字符和下划线组成。
cli-input-invalid = 该输入不是 Picacho 在此接受的请求：{ $error }
cli-stdin-is-terminal = 标准输入是终端，且指定了 --non-interactive。请通过管道传入输入，或指定一个文件。
cli-input-unreadable = 无法读取该输入：{ $error }
cli-input-too-long = 该输入超过了 Picacho 接受的长度。
cli-not-all-checked = 并非所有账号都能检查。
cli-key-reused = 这个幂等键已用于另一个不同的请求。
cli-in-progress = 最先以这个幂等键发送的请求仍在处理中。请稍后再试。
cli-declined = 你没有允许此更改，因此未执行任何操作。
cli-confirmation-required = 此更改需要你的确认，但发出请求的程序无法向你询问，因此未执行任何操作。你可以在 Picacho 中进行此更改。
cli-draft-in-use = { $reason ->
    [open] 你在 Picacho 中打开了这份草稿，因此在你关闭之前，程序无法更改或删除它。
    [scheduled] 这份草稿已排定发送，因此程序无法更改或删除它。
   *[other] 这份草稿正在发送，因此程序无法更改或删除它。
}
cli-shim-no-location = 无法确定此程序的位置：{ $error }
cli-shim-not-found = 在 { $dir } 旁边或上一层文件夹中找不到 Picacho。请重新安装 Picacho。
cli-shim-cannot-start = 无法启动 Picacho（{ $program }）：{ $error }
cli-shim-lost = 与 Picacho（{ $program }）失去联系：{ $error }
cli-shim-started-by-itself = 此程序是由它自己的另一个副本启动的。Picacho 自己的程序应在的位置是否放了它的副本？请重新安装 Picacho。
