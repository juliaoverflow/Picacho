patch-series-title = 发送补丁

patch-series-palette = 发送补丁…

patch-series-palette-keywords = git send-email format-patch 补丁 系列 封面信

patch-series-explained = 与 git send-email 一样，每个补丁作为一封单独的邮件发送，带编号，并归入第一封邮件的会话。

patch-series-choose-files = 选择补丁文件…

patch-series-choose-repository = 选择仓库…

patch-series-choose-repository-first = 请先选择一个仓库。

patch-series-range = 提交

patch-series-range-placeholder = origin/main.. 或 -3

patch-series-load = 载入

patch-series-reading = 正在读取补丁…

patch-series-from = 发件人 { $address }

patch-series-to = 收件人

patch-series-to-placeholder = 地址，用逗号分隔

patch-series-cc = 抄送

patch-series-cc-placeholder = 地址，用逗号分隔

patch-series-answer = 回复“{ $subject }”

patch-series-answer-caption = 将系列归入此邮件的会话，例如上一版本的封面信。

patch-series-prefix = 前缀

patch-series-version = 版本

patch-series-cover = 封面信

patch-series-cover-caption = 最先发送，介绍这个系列。

patch-series-cover-subject = 封面信主题

patch-series-cover-placeholder = 这个系列做什么，以及为什么

patch-series-count = { $count } 个补丁

patch-series-send =
    { $count ->
        [one] 发送
       *[other] 发送 { $count } 封邮件
    }

patch-series-sending = 正在发送…

patch-series-sent = 已发送 { $count } 封邮件。

patch-series-stopped =
    { $sent ->
        [0] 未发送任何内容：{ $error }
       *[other] 已在 { $count } 封中的第 { $sent } 封后停止：{ $error }
    }

patch-series-no-account = 请添加一个用于发送补丁的帐户。

patch-series-nothing-to-send = 请先选择要发送的补丁。

patch-series-add-recipient = 请在收件人中至少添加一个地址。

patch-series-version-invalid = 版本必须是从 1 开始的数字。

patch-series-cover-needs-subject = 请为封面信填写主题。

patch-series-not-a-patch = 这些不是 git format-patch 生成的补丁。

patch-series-file-not-a-patch = { $name } 不是 git format-patch 生成的补丁。

patch-series-not-utf8 = 补丁不是 UTF-8 文本。

patch-series-file-not-utf8 = { $name } 不是 UTF-8 文本。

patch-series-cant-read = 无法读取 { $name }。

patch-series-too-large = 补丁太大，无法发送。

patch-series-too-many = 一个系列最多可有 { $most } 个补丁。

patch-series-range-invalid = 请按 Git 接受的方式输入提交，例如 origin/main.. 或 -3。

patch-series-range-empty = 该范围内没有提交。

patch-series-not-a-repository = 无法打开该文件夹。

patch-series-no-git = 未安装 Git，或 Picacho 找不到它。

patch-series-git-failed = 无法运行 Git。

patch-series-git-too-long = Git 耗时太长，已停止。

patch-series-git-said = Git 无法写出补丁：{ $error }

patch-series-sending-soon = 正在发送 { $count } 封邮件…

patch-series-canceled = 补丁未发送。

patch-series-send-rest =
    { $count ->
        [one] 发送最后一封
       *[other] 发送其余 { $count } 封
    }

patch-series-partly-sent = { $count } 封中已发送 { $sent } 封。发送将按创建时的样子继续发送其余邮件，并归入同一会话。

patch-series-sign = 为每个补丁签名

patch-series-sign-caption = 使用你的 OpenPGP 密钥或 S/MIME 证书签名，签名放在 git am 会跳过的附件中。
