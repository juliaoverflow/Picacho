# Picacho in Brazilian Portuguese: a community translation of locales/en/preview.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

preview-view = Ver
preview-pages = Páginas
preview-text = Texto
preview-table = Tabela
preview-source = Código-fonte
preview-zoom-out = Diminuir zoom
preview-zoom-in = Aumentar zoom
preview-fit = Ajustar à largura
preview-wrap = Quebrar linhas
preview-summary-pdf = { $pages ->
        [one] PDF · { $pages } página
       *[other] PDF · { $pages } páginas
    }
preview-summary-table = { $rows ->
        [one] { $rows } linha
       *[other] { $rows } linhas
    } × { $columns ->
        [one] { $columns } coluna
       *[other] { $columns } colunas
    }
preview-summary-text = { $encoding } · { $lines ->
        [one] { $lines } linha
       *[other] { $lines } linhas
    }
preview-summary-document = Texto lido do documento (sem o layout)
preview-pdf-no-pages = { $error } O texto é mostrado no lugar.
preview-more-pages = { $count ->
        [one] Mais { $count } página não é mostrada.
       *[other] Mais { $count } páginas não são mostradas.
    }
preview-truncated = Este arquivo é longo: só o começo é mostrado.
preview-bidi = { $count ->
        [one] Este texto tem um caractere que muda a ordem em que o texto é mostrado. Ele é mostrado como seu código (como ⟨U+202E⟩), para não disfarçar o texto.
       *[other] Este texto tem { $count } caracteres que mudam a ordem em que o texto é mostrado. Eles são mostrados como seus códigos (como ⟨U+202E⟩), para não disfarçarem o texto.
    }
preview-loading = Abrindo { $name }…
preview-pdf-text-loading = Lendo o texto do PDF…
preview-page-of = Página { $page } de { $count }
preview-read-only = Pré-visualização somente leitura: nada neste arquivo é executado, e nada a que ele aponta é carregado.
preview-copy-text = Copiar texto
preview-copied = O texto foi copiado para a área de transferência.
preview-open-elsewhere = Abrir em outro app
preview-file-too-large = Este arquivo é grande demais para pré-visualizar. Abra-o em outro app ou salve-o.
preview-not-text = Este arquivo não é texto, então não pode ser mostrado como texto.
preview-no-text = Não foi possível ler texto deste arquivo.
preview-pdf-invalid = Este não é um PDF que o Picacho consiga ler, ou está danificado.
preview-pdf-encrypted = Este PDF é protegido por senha, então as páginas não podem ser mostradas.
preview-pdf-no-such-page = Esta página não está no PDF.
preview-pdf-page-size-invalid = O tamanho desta página não é válido.
preview-pdf-page-unreadable = Não foi possível desenhar esta página.
preview-pdf-too-slow = Esta página demorou demais para ser desenhada, então o desenho foi interrompido.
preview-pdf-renderer-stopped = Não foi possível desenhar as páginas do PDF: o desenho parou, talvez porque o arquivo precise de memória demais.

preview-document = Documento
preview-summary-word = { $blocks ->
        [one] Documento · { $blocks } parágrafo
       *[other] Documento · { $blocks } parágrafos
    }
preview-summary-sheets = { $sheets ->
        [one] { $sheets } planilha
       *[other] { $sheets } planilhas
    }
preview-sheet-number = Planilha { $n }
preview-pdf-encrypted-ask = Este PDF é protegido por senha. Digite-a para mostrar as páginas e o texto.
preview-pdf-password = Senha
preview-pdf-unlock = Abrir
preview-pdf-wrong-password = Essa senha não abre este PDF.
preview-pdf-password-kept = A senha é usada só para abrir este PDF aqui, e é esquecida quando a pré-visualização fecha.
preview-pdf-unsupported-encryption = Este PDF é criptografado de um jeito que o Picacho não consegue ler.
preview-pdf-text-progress = Lendo o texto do PDF: página { $page } de { $count }…
preview-pdf-no-text = Este PDF não tem texto legível: as páginas podem ser imagens (uma digitalização).

preview-server-couldnt-convert = O servidor de e-mail não conseguiu converter este arquivo para a visualização.
