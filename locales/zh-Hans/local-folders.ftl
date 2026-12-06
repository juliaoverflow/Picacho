# Picacho in Simplified Chinese: a community translation of locales/en/local-folders.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

## 检查名称与位置

local-folders-enter-a-name = 请输入文件夹名称。
local-folders-name-too-long = 文件夹名称最多只能有 { $max } 字节。
local-folders-name-characters = 文件夹名称不能包含 / \ : * ? " < > | 或控制字符。
local-folders-name-dots = 文件夹名称不能以句点开头或结尾。
local-folders-name-reserved = “{ $name }”是这部设备的保留名称，请选择其他名称。
local-folders-too-deep = 文件夹最多只能嵌套 { $max } 层。
local-folders-folder-exists = 这里已经有名为“{ $name }”的文件夹。
local-folders-folder-missing = 本机文件夹 { $path } 已不存在。
local-folders-cant-move-into-itself = 文件夹不能移到自己或自己的子文件夹中。
local-folders-already-there = 这些邮件已经在这个文件夹中。
local-folders-cant-remove-from-mailbox = 可以从这个邮箱归档邮件，但无法从服务器移除：其邮件保存在其他文件夹中。
local-folders-message-missing = 这封邮件已不在它的本机文件夹中。
local-folders-message-too-large = 这封邮件太大，无法打开。
local-folders-couldnt-write = 无法写入 { $path }。
local-folders-couldnt-delete = 无法删除 { $path }。

## 文件夹的存放位置

local-folders-location-unavailable = 无法使用本机文件夹的位置 { $path }。请连接其磁盘，或选择其他位置。
local-folders-location-not-absolute = 请使用完整路径选择文件夹。
local-folders-location-not-a-folder = 这不是文件夹。
local-folders-location-overlaps = 本机文件夹无法存放在那里：请选择 Picacho 数据以外的文件夹，且不能是整个磁盘。
local-folders-location-not-empty = 请选择空文件夹，或只包含 Maildir 文件夹的文件夹：本机文件夹会把其中的每个文件夹都视为邮件。

## 页面

local-folders-title = 本机文件夹
local-folders-more = 更多
local-folders-search = 搜索发件人、收件人与主旨
local-folders-folder-name = 文件夹名称
local-folders-new-folder = 添加本机文件夹…
local-folders-new-folder-inside = 在内部添加文件夹…
local-folders-move-folder = 将文件夹移到…
local-folders-to-the-top = 移到最上层
local-folders-show-in-files = 在文件管理员中显示
local-folders-change-location = 变更位置…
local-folders-default-location = 保存在 Picacho 的数据文件夹中
local-folders-choose = 选择
local-folders-location-set = 本机文件夹现在保存在 { $path }。
local-folders-none = 尚无本机文件夹。创建一个，即可将邮件保存在这部设备上，不属于任何账号。
local-folders-intro = 请选择文件夹。保存在这里的邮件不属于任何账号：可从邮箱的菜单将其归档到这里，或从账号中将邮件复制到这里。
local-folders-all-folders = 所有文件夹
local-folders-folder-actions = 文件夹操作
local-folders-message-actions = 邮件操作
local-folders-close-preview = 关闭预览
local-folders-count = { $count ->
        [one] { $shown } 封邮件
       *[other] { $shown } 封邮件
    }
local-folders-picked = { $count ->
        [one] 已选取 { $shown } 封
       *[other] 已选取 { $shown } 封
    }
local-folders-none-match = 没有符合搜索条件的邮件。
local-folders-folder-empty = 这个文件夹是空的。
local-folders-unknown-sender = 未知发件人
local-folders-from = 发件人
local-folders-to = 收件人
local-folders-cc = 副本
local-folders-date = 日期
local-folders-move = 移到…
local-folders-restore = 移到账号…
local-folders-stop = 停止
local-folders-stopped = 已在处理完其余项目前停止
local-folders-busy = 请等待此项作业完成：{ $job }
local-folders-save-file = 另存为文件…
local-folders-saved-file = 已保存 { $path }

## 菜单

local-folders-copy-to-local = { $count ->
        [one] 复制到本机文件夹…
       *[other] 复制到本机文件夹…
    }
local-folders-move-to-local = { $count ->
        [one] 移到本机文件夹…
       *[other] 移到本机文件夹…
    }
local-folders-move-to-folder = { $count ->
        [one] 移到文件夹…
       *[other] 将所选项目移到文件夹…
    }
local-folders-copy-to-folder = { $count ->
        [one] 复制到文件夹…
       *[other] 将所选项目复制到文件夹…
    }
local-folders-copy-to-account = { $count ->
        [one] 复制到账号…
       *[other] 将所选项目复制到账号…
    }
local-folders-move-to-account = { $count ->
        [one] 移到账号…
       *[other] 将所选项目移到账号…
    }
local-folders-archive-mailbox = 归档到本机文件夹…
local-folders-new-named = 添加文件夹 { $folder }

## 对话框

local-folders-new-folder-title = 添加本机文件夹
local-folders-rename-title = 重命名本机文件夹
local-folders-create = 创建
local-folders-new-at-top = 本机文件夹最上层的一个文件夹。
local-folders-new-inside = { $folder } 内部的一个文件夹。
local-folders-new-for-messages = { $count ->
        [one] 为这封邮件创建的文件夹，位于本机文件夹最上层。
       *[other] 为这 { $shown } 封邮件创建的文件夹，位于本机文件夹最上层。
    }
local-folders-rename-caption = { $folder } 的新名称。
local-folders-delete-folder-body = { $count ->
        [one] { $folder }、其 { $shown } 封邮件与内部的文件夹，都会从这部设备上永久删除。
       *[other] { $folder }、其 { $shown } 封邮件与内部的文件夹，都会从这部设备上永久删除。
    }
local-folders-delete-body = { $count ->
        [one] 这封邮件会从这部设备上永久删除。除非你曾复制过，否则其他地方都不会保留。
       *[other] 这 { $shown } 封邮件会从这部设备上永久删除。除非你曾复制过，否则其他地方都不会保留。
    }
local-folders-move-title = 移到本机文件夹
local-folders-move-body = { $count ->
        [one] 这封邮件会先保存在这部设备的 { $folder } 中，然后从其服务器删除（Gmail 则是移到垃圾箱）。
       *[other] 这 { $shown } 封邮件会先保存在这部设备的 { $folder } 中，然后从其服务器删除（Gmail 则是移到垃圾箱）。
    }
local-folders-move-confirm = 移动
local-folders-archive-title = 归档到本机文件夹
local-folders-archive-intro = 将 { $account } 的 { $mailbox } 保存在这部设备上，每封邮件都维持送达时的原样，存放在不属于任何账号的本机文件夹中。
local-folders-into = 存入
local-folders-which = 邮件
local-folders-all-mail = 全部
local-folders-older-than = { $days ->
        [30] 超过一个月
        [90] 超过 3 个月
        [365] 超过一年
        [730] 超过 2 年
       *[other] 超过 { $days } 天
    }
local-folders-remove-from-server = 从服务器移除
local-folders-remove-caption = 每封邮件保存到这里后，就会从服务器删除（Gmail 则是移到垃圾箱）。已在该文件夹中的邮件视为已保存。
local-folders-archive-whole = 会先在服务器上列出整个邮箱，因此尚未下载到这部设备的邮件也会一并归档。
local-folders-archive = 归档
local-folders-archive-and-remove = 归档并移除

## 进度与结果

local-folders-copying = { $count ->
        [one] 正在将 { $shown } 封邮件复制到 { $place }…
       *[other] 正在将 { $shown } 封邮件复制到 { $place }…
    }
local-folders-moving = { $count ->
        [one] 正在将 { $shown } 封邮件移到 { $place }…
       *[other] 正在将 { $shown } 封邮件移到 { $place }…
    }
local-folders-archiving = 正在归档到 { $place }…
local-folders-archiving-removing = 正在归档到 { $place }，并从服务器移除…
local-folders-importing = 正在导入到 { $place }…
local-folders-restoring = { $count ->
        [one] 正在将 { $shown } 封邮件移到 { $place }…
       *[other] 正在将 { $shown } 封邮件移到 { $place }…
    }
local-folders-copied-to = { $count ->
        [one] 已将 { $shown } 封邮件复制到 { $place }
       *[other] 已将 { $shown } 封邮件复制到 { $place }
    }
local-folders-moved-to = { $count ->
        [one] 已将 { $shown } 封邮件移到 { $place }
       *[other] 已将 { $shown } 封邮件移到 { $place }
    }
local-folders-restored-to = { $count ->
        [one] 已将 { $shown } 封邮件加入 { $place }
       *[other] 已将 { $shown } 封邮件加入 { $place }
    }
local-folders-imported-into = { $count ->
        [one] 已将 { $shown } 封邮件导入到 { $place }
       *[other] 已将 { $shown } 封邮件导入到 { $place }
    }
local-folders-exported = { $count ->
        [one] 已导出 { $shown } 封邮件
       *[other] 已导出 { $shown } 封邮件
    }
local-folders-already-kept = { $count ->
        [one] 其中 { $shown } 封原本就在那里
       *[other] 其中 { $shown } 封原本就在那里
    }
local-folders-deleted = { $count ->
        [one] 已删除 { $shown } 封邮件
       *[other] 已删除 { $shown } 封邮件
    }
local-folders-deleted-folder = { $count ->
        [one] 已删除 { $folder } 与 { $shown } 封邮件
       *[other] 已删除 { $folder } 与 { $shown } 封邮件
    }

## 加密

local-folders-key-missing = 本机文件夹的密钥不在这部设备的钥匙圈中，因此无法打开其加密邮件。
local-folders-key-not-saved = 无法将本机文件夹的密钥保存在钥匙圈中，因此没有加密任何内容。
local-folders-other-key = 这封邮件是在另一部设备或设置档上加密的，使用的密钥不在这里。
local-folders-converting = 正在将本机文件夹转为采用数据库的加密…
local-folders-converted = 本机文件夹现在采用数据库的加密。

## 垃圾箱

local-folders-trash-stays = 本机文件夹的垃圾箱无法重命名、移动或删除；请改为清空它。
local-folders-empty-trash-body = 本机文件夹垃圾箱中的所有内容都会从这部设备上永久删除。
local-folders-emptied = { $count ->
        [one] 已清空垃圾箱：已删除 { $shown } 封邮件
       *[other] 已清空垃圾箱：已删除 { $shown } 封邮件
    }
local-folders-to-trash-menu = { $count ->
        [one] 移到垃圾箱
       *[other] 将所选项目移到垃圾箱
    }
local-folders-to-trash = { $count ->
        [one] 已将 { $shown } 封邮件移到垃圾箱
       *[other] 已将 { $shown } 封邮件移到垃圾箱
    }
local-folders-folder-to-trash-menu = 将文件夹移到垃圾箱
local-folders-delete-folder-for-good = 永久删除文件夹…
local-folders-folder-to-trash = { $count ->
        [one] 已将 { $folder } 与其 { $shown } 封邮件移到垃圾箱
       *[other] 已将 { $folder } 与其 { $shown } 封邮件移到垃圾箱
    }

## 从服务器归档

local-folders-unlisted = { $count ->
        [one] 服务器上有 { $shown } 封邮件无法列出，已留在原处
       *[other] 服务器上有 { $shown } 封邮件无法列出，已留在原处
    }
local-folders-offline = 无法连接到服务器，因此只归档了这部设备上的邮件

## 预览

local-folders-show-html = 显示格式
local-folders-plain-text = 纯文字
local-folders-load-remote = 加载远程内容
local-folders-save-attachment = 保存 { $name }

local-folders-synced = 由其他应用同步（mbsync、offlineimap）

local-folders-synced-on = 本机文件夹的文件会保持原样，供负责同步的应用使用，该应用所做的更改会即时显示在此。

local-folders-synced-off = Picacho 的数据加密时，本机文件夹的文件也会再次加密。

local-folders-synced-needs-location = 只有你选择的位置才能由其他应用同步。

local-folders-layout-nested = 文件夹内含文件夹（mbsync“Verbatim”）

local-folders-layout-maildir-plus = Maildir++：收件箱位于顶层，.文件夹.子文件夹

local-folders-layout-flat = 扁平：文件夹.子文件夹（offlineimap）

local-folders-name-dots-flat = 此处的文件夹名称不能包含点：这个位置以点分隔文件夹。

local-folders-inbox-is-the-root = 在 Maildir++ 位置中，收件箱就是该位置本身：其中没有文件夹，也不能有其他文件夹叫做 INBOX。

local-folders-synced-zero-access = 这封邮件自身的加密无法保存在由其他应用同步的文件夹中：它会以可读的形式到达该应用的服务器。
