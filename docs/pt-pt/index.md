---
title: ARGVUS Connect
description: Google Drive no ambiente de trabalho Linux, montado como uma pasta só de leitura através do FUSE.
---

# ARGVUS Connect

O ARGVUS Connect mostra o seu Google Drive como uma pasta no ambiente de trabalho Linux. A pasta é montada com FUSE3 e é só de leitura: pode abrir, ler e copiar ficheiros dela, mas escrever nela falha com `Read-only file system`. O envio de ficheiros e a sincronização bidirecional não fazem parte desta versão.

O ARGVUS Connect é um projeto independente e opcional. Não precisa do ambiente de trabalho ARGVUS, mas funciona com ele: quando o `argvus` está instalado, `argvus connect` inicia o ARGVUS Connect e ele segue o tema e o idioma do ARGVUS.

```bash
argvus-connect                  # window (or the terminal interface without a display)
argvus-connect --tui            # terminal interface
argvus-connect status
argvus connect status           # same command through the ARGVUS CLI
```

## Limitações

- A pasta é só de leitura. Envio, edições, eliminações e novas pastas não são suportados.
- O Google Fotos não é suportado. Desde 31 de março de 2025, a API da Biblioteca do Google Fotos só dá acesso aos conteúdos criados pela própria aplicação, pelo que uma biblioteca de fotos inteira não pode ser montada.
- Os Documentos, Folhas de Cálculo e Apresentações do Google aparecem como ficheiros de ligação que abrem no navegador (veja a secção sobre a pasta abaixo).

## Pacotes

| Pacote | Obrigatório | Fornece |
|---|---|---|
| `argvus-connect` | Sim | O comando `argvus-connect`, a janela, a interface de terminal, o serviço em segundo plano e a entrada do ambiente de trabalho. Depende de `dbus`, `fuse3`, `gtk4`, `glib2`, `hicolor-icon-theme`, `xdg-utils`, `gcc-libs` e `glibc`. Não precisa do ambiente de trabalho ARGVUS. |
| `argvus` | Opcional | O comando `argvus connect`, e o tema e o idioma do ARGVUS. |
| `gnome-keyring` | Opcional, recomendado | Guarda o início de sessão no Google. Qualquer fornecedor Secret Service funciona. |

```bash
sudo pacman -S argvus-connect
```

Quando o `argvus-connect` não está instalado, `argvus connect` termina e mostra o comando de instalação.

## Configurar o cliente Google

O ARGVUS Connect não inclui um cliente Google. Cada utilizador cria um cliente OAuth num projeto próprio do Google Cloud, no **Google Auth Platform**. As alterações no Google Auth Platform podem demorar alguns minutos a ser aplicadas.

1. Abra a [consola do Google Cloud](https://console.cloud.google.com/) e crie um projeto, ou selecione um projeto existente no seletor de projetos no topo da página.
2. Ative a API do Google Drive: aceda a **APIs & Services** > **Library**, procure **Google Drive API** e escolha **Enable**.
3. Abra o **Google Auth Platform**. Se o projeto ainda não tiver configuração, escolha **Get started** e preencha:
   - **App information**: um nome para a aplicação (por exemplo, "ARGVUS Connect") e o seu e-mail de suporte;
   - **Audience**: **External**;
   - **Contact information**: o seu e-mail.

   Aceite a política de dados do utilizador e escolha **Create**.
4. Aceda a **Data Access** > **Add or remove scopes**, adicione `https://www.googleapis.com/auth/drive.readonly` (aparece como Google Drive API, `.../auth/drive.readonly`) e, depois, escolha **Update** e **Save**. É um âmbito restrito: o ARGVUS Connect apenas lê ficheiros.
5. Escolha em **Audience** como a aplicação será publicada. Há duas opções:
   - **Testing** (predefinida): em **Test users**, escolha **Add users** e adicione a conta Google exata com a qual vai iniciar sessão. Só as contas listadas podem iniciar sessão. O Google expira o início de sessão das aplicações em Testing após 7 dias, pelo que tem de voltar a iniciar sessão todas as semanas.
   - **In production**: escolha **Publish app**. Não são necessários utilizadores de teste, e o início de sessão não expira todas as semanas. Como o Google não verificou a aplicação, o navegador mostra "Google hasn't verified this app": escolha **Advanced**, aceda à aplicação e permita o acesso. A verificação não é necessária para uso próprio.
6. Aceda a **Clients** > **Create client**, defina **Application type** como **Desktop app**, indique um nome qualquer e escolha **Create**. Transfira o ficheiro JSON do cliente, pelo botão de transferência na janela ou mais tarde pela lista de clientes.
7. Entregue o cliente ao ARGVUS Connect de uma destas formas:

```bash
argvus-connect configure --credentials-file ~/Downloads/client_secret_….json
argvus-connect configure --client-id YOUR_CLIENT_ID --client-secret YOUR_CLIENT_SECRET
```

Na janela, use **Configurar cliente Google** e depois **Importar ficheiro do cliente**, ou cole o ID e o segredo do cliente. Alterar o cliente termina a sessão, porque um início de sessão pertence ao cliente que o emitiu. Depois, inicie sessão com `argvus-connect login`, como descrito na secção seguinte.

## Iniciar sessão e montar

```bash
argvus-connect login
```

O comando mostra o endereço de início de sessão e abre-o no navegador quando há um ecrã disponível. O início de sessão termina numa página servida em `127.0.0.1`. O comando aguarda o resultado. Um início de sessão que não termina por si é interrompido após cinco minutos.

Depois de iniciar sessão com sucesso, o Google Drive é montado em `~/Google Drive` quando `mount.automount` está ativo, que é o predefinido. Também pode montar e desmontar manualmente:

```bash
argvus-connect mount
argvus-connect unmount
```

## A pasta

- O ponto de montagem predefinido é `~/Google Drive`. Defina `mount.path` na configuração para usar outro caminho absoluto. A pasta é criada quando não existe. Um diretório que não está vazio é recusado, porque os ficheiros por baixo de um ponto de montagem ficariam ocultos.
- Escrever na pasta falha com `Read-only file system`.
- Os Documentos, Folhas de Cálculo, Apresentações e outros ficheiros nativos do Google aparecem como ficheiros de ligação `.desktop`, por exemplo `Plano.desktop`. Ao abrir um, o documento abre no navegador. Ficheiros nativos sem ligação web, e ficheiros no lixo, não são mostrados.
- Uma `/` no nome de um ficheiro aparece como `／` (barra de largura total). Quando duas entradas da mesma pasta têm o mesmo nome, a segunda recebe um número: `relatório (2).pdf`, ou `Fotos (2)` para uma pasta ou para um nome sem extensão. Os números mantêm-se iguais entre reinícios.
- As alterações no Google Drive são verificadas a cada 60 segundos por predefinição. **Procurar alterações** na janela ou na interface de terminal, ou `argvus-connect sync`, verifica agora.

## Interfaces

| Comando | Resultado |
|---|---|
| `argvus-connect` | Abre a janela GTK quando há um ecrã disponível. Caso contrário, abre a interface de terminal. |
| `argvus-connect --gui` | Abre a janela GTK. A janela abre em `1380 × 840`, o tamanho do Control Center do ARGVUS; no ARGVUS flutua, centrada no ecrã. |
| `argvus-connect --tui` | Abre a interface de terminal. Iniciada fora de um terminal, abre um através de `argvus tui-terminal` quando o ARGVUS está instalado. |
| `argvus-connect status [--json]` | Mostra a conta, a montagem, as atualizações e a cache. `--json` imprime o estado em JSON. |
| `argvus-connect configure` | Define o cliente Google (`--client-id` com `--client-secret`, ou `--credentials-file`). |
| `argvus-connect login` | Inicia sessão no Google Drive e aguarda o resultado. |
| `argvus-connect logout` | Termina a sessão. |
| `argvus-connect mount`, `unmount` | Monta ou desmonta a pasta. |
| `argvus-connect sync` | Verifica agora se há alterações no Google Drive. |
| `argvus-connect clear-cache` | Remove os blocos de ficheiros transferidos. |

`--gui` e `--tui` não podem ser combinados. Os mesmos comandos estão disponíveis como `argvus connect`, com os mesmos argumentos, por exemplo `argvus connect --tui` ou `argvus connect sync`.

A janela e a interface de terminal mostram o mesmo estado e oferecem as mesmas ações.

## Iniciar com a sessão

A janela e a interface de terminal oferecem **Iniciar com a sessão**, que ativa a unidade de utilizador do systemd `argvus-connect.service`. Com ela ativa, a pasta é montada quando inicia sessão. **Não iniciar com a sessão** desativa a unidade. Sem ela, o serviço em segundo plano arranca quando uma interface ou um comando o precisa.

## Terminar sessão, desmontar e cache

- **Terminar sessão** desmonta a pasta, remove o início de sessão guardado no porta-chaves e limpa a cache e o instantâneo do índice. O ARGVUS Connect não pede ao Google que revogue a autorização.
- **Desmontar** remove a pasta do gestor de ficheiros. Os ficheiros continuam no Google Drive. Se um ficheiro da pasta estiver aberto, a pasta é desligada de imediato e o ficheiro aberto continua a ser lido até ser fechado. Se a pasta ainda estiver no lugar, a desmontagem indica que há ficheiros abertos: feche-os e desmonte novamente.
- **Limpar cache** apaga as cópias transferidas. Voltam a ser transferidas quando forem abertas.

A cache e o instantâneo do índice ficam em `$XDG_CACHE_HOME/argvus/connect` (predefinido `~/.cache/argvus/connect`). A cache guarda até `cache.limit_mib` MiB de blocos de ficheiros.

## Configuração

O ficheiro de configuração é `$XDG_CONFIG_HOME/argvus/connect/config.toml` (predefinido `~/.config/argvus/connect/config.toml`). É privado (modo 0600) porque guarda o seu cliente OAuth. O serviço em segundo plano é quem o escreve; a janela, a interface de terminal e a linha de comandos alteram a configuração através do serviço.

```toml
version = 1

[google]
client_id = "YOUR_CLIENT_ID.apps.googleusercontent.com"
client_secret = "YOUR_CLIENT_SECRET"

[mount]
# path = "/home/you/Google Drive"   # empty: ~/Google Drive
automount = true

[cache]
limit_mib = 2048

[sync]
poll_interval_seconds = 60
```

| Chave | Predefinição | Significado |
|---|---|---|
| `google.client_id`, `google.client_secret` | vazio | O seu cliente OAuth (Aplicação para computador). |
| `mount.path` | `~/Google Drive` | Ponto de montagem. Tem de ser um caminho absoluto. |
| `mount.automount` | `true` | Monta a unidade quando o serviço arranca com uma conta com sessão iniciada. |
| `cache.limit_mib` | `2048` | Espaço em disco para os blocos de ficheiros transferidos, em MiB. O mínimo é 64. |
| `sync.poll_interval_seconds` | `60` | Segundos entre verificações de alterações remotas. O mínimo é 15. |

O token de atualização não está neste ficheiro. Fica guardado no porta-chaves Secret Service, por exemplo o GNOME Keyring.

## Resolução de problemas

- **"ARGVUS Connect has not completed the Google verification process. The app is currently being tested, and can only be accessed by developer-approved testers."** (Error 403: access_denied). A conta Google escolhida no navegador não é um utilizador de teste. Adicione-a em **Audience** > **Test users**, ou publique a aplicação, e depois execute novamente `argvus-connect login`.
- **Sessão terminada todas as semanas.** A aplicação está no estado **Testing**, e o Google expira o início de sessão ao fim de 7 dias. Inicie sessão novamente com `argvus-connect login`, ou publique a aplicação (**Audience** > **Publish app**).
- **Aviso de que o Google não verificou a aplicação.** Esperado para uma aplicação que criou para si, inclusive em produção. Escolha **Advanced** e continue para uso próprio.
- **"No keyring service is running" (nenhum serviço de porta-chaves em execução).** Instale e inicie o `gnome-keyring` ou outro fornecedor Secret Service, e depois inicie sessão novamente. Se o porta-chaves estiver bloqueado ("O porta-chaves está bloqueado"), desbloqueie-o e tente de novo.
- **"Ainda há ficheiros abertos em …", ou "Device or resource busy" ao desmontar.** Um programa está a usar um ficheiro da pasta. Feche-o e desmonte novamente.
- **"is not empty" ao montar.** A pasta de montagem já tem ficheiros. Mova ou esvazie essa pasta, ou defina `mount.path` para outro diretório.
- **"Não é possível aceder ao Google Drive".** Verifique a ligação de rede e depois execute `argvus-connect sync`.
- **"Não é possível usar a cache".** Execute `argvus-connect clear-cache`. Se persistir, verifique o espaço livre em `$XDG_CACHE_HOME/argvus/connect`.
- **Registos do serviço.** Execute `journalctl --user -u argvus-connect.service`.
