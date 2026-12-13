# Ask Your Inbox: questions answered from mail, attachments, events and notes on this device, with citations (src/manage/ask, src/display/ask.rs), and the model server it may use (src/sync/model_server.rs). Product names (Ollama, llama.cpp, LM Studio, Tailscale) stay as they are.

ask-turn-on-first = Turn on Ask Your Inbox in Settings → Local AI first.

ask-type-a-question = Type a question.

ask-no-model = No model can answer here yet. Set up a model server, or download Qwen3 under Summaries.

# $model: the model's name, as "qwen3:14b" or "Apple Foundation Models".
ask-empty-answer = { $model } gave no answer.

# src/sync/model_server.rs: why a model server can't be asked.

ask-server-bad-address = That isn’t a server address. Use http:// or https:// with a host, as http://127.0.0.1:11434.

ask-server-off = Your organization doesn’t allow sending mail to model servers.

ask-server-internet = That server is on the internet. Only servers on this device or your own network can be used.

ask-server-not-this-computer = Only a model server on this device can be used here.

ask-server-unresolved = That server’s name couldn’t be found.

ask-server-unreachable = Couldn’t reach the model server.

# $status: an HTTP status code, as 404.
ask-server-answered = The model server answered { $status }.

ask-server-unreadable = The model server’s answer couldn’t be read.

ask-server-choose-a-model = Choose a model.

ask-server-bad-key = That key can’t be used.

# A kind of server other than Ollama, llama.cpp and LM Studio.
ask-server-kind-other = Other server

# Settings → Privacy, what the organization's policy sets.

ask-policy-sets-no-model-servers = Mail is never sent to model servers.

ask-policy-sets-model-servers-here = Only model servers on this device can be used.

# $key: the policy's setting, as ModelServers.
ask-policy-invalid-model-servers = The policy’s { $key } isn’t valid, so nothing is sent to model servers.

# src/display/ask_inbox.rs: the Ask Your Inbox dialog.

ask-inbox-ask-your-inbox = Ask Your Inbox

# Words the command palette also finds Ask Your Inbox by.
ask-inbox-palette-keywords = question answer AI search mail

ask-inbox-placeholder = Ask about your mail, as “When does my car insurance renew?”

ask-inbox-ask = Ask

ask-inbox-stop = Stop

ask-inbox-caption = Answers come from mail, attachments, events and notes on this device, with a link to where each fact comes from.

ask-inbox-searching = Looking through your mail…

# $model: the model's name, as "qwen3:14b".
ask-inbox-writing = { $model } is writing the answer…

ask-inbox-writing-plain = Writing the answer…

ask-inbox-nothing-found = Nothing on this device matches. Try other words.

ask-inbox-uncited = This answer cites nothing. Check it before you rely on it.

ask-inbox-sources = Sources

# A PDF attachment's page a source is on.
ask-inbox-page = page { $page }

# $model: the model's name; $count: how many emails, pages, events and notes it read.
ask-inbox-answered-by = { $count ->
    [one] Answered by { $model } from 1 item on this device.
   *[other] Answered by { $model } from { $count } items on this device.
}

ask-inbox-check = Mail can try to mislead a model. Check what matters in the sources.

# For a model server on another computer.
ask-inbox-withheld = { $count ->
    [one] 1 encrypted item was left out for the model server.
   *[other] { $count } encrypted items were left out for the model server.
}

# Settings → Local AI → Ask Your Inbox.

ask-inbox-switch-caption = Answer questions from mail, attachments, events and notes on this device, with links to where each answer comes from.

ask-inbox-who = Ask a question

ask-inbox-who-caption = A model server answers where one is set up, else Apple’s model, Gemini Nano or Qwen3 where it’s on this device. Also in the command palette.

ask-inbox-open = Open Ask Your Inbox

ask-inbox-use-a-server = Use a model server

ask-inbox-server-caption = Ollama, llama.cpp, LM Studio or another server with an OpenAI-compatible API, on this device or your own network. Encrypted mail goes only to one on this device.

ask-inbox-server-caption-here = Ollama, llama.cpp, LM Studio or another server with an OpenAI-compatible API, on this device.

ask-inbox-server-kind = Server

ask-inbox-address = Address

ask-inbox-address-caption = Leave empty for the server’s usual address on this device. A server on your network or tailnet: its address there, as http://192.168.1.20:11434.

ask-inbox-model = Model

ask-inbox-find-models = Find Models

ask-inbox-no-models = The server lists no models.

ask-inbox-key = Key

ask-inbox-key-caption = Only if the server asks for one. Kept in the system’s keychain.

ask-inbox-key-kept = A key is kept in the system’s keychain. Type another to replace it.

ask-inbox-key-placeholder = Key

ask-inbox-forget-key = Forget Key

ask-inbox-context = Context

ask-inbox-context-caption = How much the model reads at once. Larger finds more, if the server is set up for it.

# $size: thousands of tokens, as 8.
ask-inbox-context-k = { $size }K

ask-inbox-save = Save

ask-inbox-saving = Saving…

ask-inbox-server-saved = Saved.

# The model server, as summaries and writing help credit it.
ask-server-service-name = Your model server

ask-server-private = Encrypted mail isn’t sent to a model server on another computer, and nothing on this device summarizes it.

ask-inbox-server-summaries = Use it for summaries

ask-inbox-server-summaries-caption = New mail is sent to the server to be summarized as it arrives. Encrypted mail only to a server on this device.

ask-inbox-server-writing = Use it for writing help

ask-inbox-server-writing-caption = Your draft and the message you answer are sent to the server when you ask for help. Encrypted mail only to a server on this device.
