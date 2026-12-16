---
title: ARGVUS Connect
description: Google Drive no desktop Linux, montado como uma pasta somente leitura por meio do FUSE.
---

# ARGVUS Connect

O ARGVUS Connect mostra o seu Google Drive como uma pasta no desktop Linux. A pasta é montada com FUSE3 e é somente leitura: você pode abrir, ler e copiar arquivos dela, mas gravar nela falha com `Read-only file system`. Envio de arquivos e sincronização em duas vias não fazem parte desta versão.

O ARGVUS Connect é um projeto independente e opcional. Ele não precisa do desktop ARGVUS, mas funciona com ele: quando o `argvus` está instalado, `argvus connect` inicia o ARGVUS Connect e ele segue o tema e o idioma do ARGVUS.

```bash
argvus-connect                  # window (or the terminal interface without a display)
argvus-connect --tui            # terminal interface
argvus-connect status
argvus connect status           # same command through the ARGVUS CLI
```

## Limitações

- A pasta é somente leitura. Envio, edições, exclusões e novas pastas não são suportados.
- O Google Fotos não é suportado. Desde 31 de março de 2025, a API da Biblioteca do Google Fotos só dá acesso às mídias criadas pelo próprio aplicativo, então uma biblioteca inteira de fotos não pode ser montada.
- Documentos, Planilhas e Apresentações do Google aparecem como arquivos de link que abrem no navegador (veja a seção sobre a pasta abaixo).

## Pacotes

| Pacote | Obrigatório | Fornece |
|---|---|---|
| `argvus-connect` | Sim | O comando `argvus-connect`, a janela, a interface de terminal, o serviço em segundo plano e a entrada do desktop. Depende de `dbus`, `fuse3`, `gtk4`, `glib2`, `hicolor-icon-theme`, `xdg-utils`, `gcc-libs` e `glibc`. Não precisa do desktop ARGVUS. |
| `argvus` | Opcional | O comando `argvus connect`, e o tema e o idioma do ARGVUS. |
| `gnome-keyring` | Opcional, recomendado | Guarda o login do Google. Qualquer provedor Secret Service funciona. |

```bash
sudo pacman -S argvus-connect
```

Quando o `argvus-connect` não está instalado, `argvus connect` para e mostra o comando de instalação.

## Configurar o cliente do Google

O ARGVUS Connect não inclui um cliente do Google. Cada usuário cria um cliente OAuth em um projeto próprio do Google Cloud, no **Google Auth Platform**. As alterações no Google Auth Platform podem levar alguns minutos para serem aplicadas.

1. Abra o [console do Google Cloud](https://console.cloud.google.com/) e crie um projeto, ou selecione um projeto existente no seletor de projetos no topo da página.
2. Ative a API do Google Drive: vá em **APIs & Services** > **Library**, pesquise **Google Drive API** e escolha **Enable**.
3. Abra o **Google Auth Platform**. Se o projeto ainda não tiver configuração, escolha **Get started** e preencha:
   - **App information**: um nome para o app (por exemplo, "ARGVUS Connect") e o seu e-mail de suporte;
   - **Audience**: **External**;
   - **Contact information**: o seu e-mail.

   Aceite a política de dados do usuário e escolha **Create**.
4. Vá em **Data Access** > **Add or remove scopes**, adicione `https://www.googleapis.com/auth/drive.readonly` (aparece como Google Drive API, `.../auth/drive.readonly`) e depois escolha **Update** e **Save**. É um escopo restrito: o ARGVUS Connect apenas lê arquivos.
5. Escolha em **Audience** como o app será publicado. Há duas opções:
   - **Testing** (padrão): em **Test users**, escolha **Add users** e adicione a conta do Google exata com a qual você vai entrar. Só as contas listadas podem entrar. O Google expira o login de apps em Testing após 7 dias, então você precisa entrar de novo a cada semana.
   - **In production**: escolha **Publish app**. Não são necessários usuários de teste, e o login não expira toda semana. Como o Google não verificou o app, o navegador mostra "Google hasn't verified this app": escolha **Advanced**, acesse o app e permita o acesso. A verificação não é necessária para uso próprio.
6. Vá em **Clients** > **Create client**, defina **Application type** como **Desktop app**, informe qualquer nome e escolha **Create**. Baixe o arquivo JSON do cliente, pelo botão de download na janela ou depois pela lista de clientes.
7. Entregue o cliente ao ARGVUS Connect de uma destas formas:

```bash
argvus-connect configure --credentials-file ~/Downloads/client_secret_….json
argvus-connect configure --client-id YOUR_CLIENT_ID --client-secret YOUR_CLIENT_SECRET
```

Na janela, use **Configurar cliente do Google** e depois **Importar arquivo do cliente**, ou cole o ID e o segredo do cliente. Trocar o cliente encerra a sessão, porque um login pertence ao cliente que o emitiu. Depois, entre com `argvus-connect login`, como descrito na seção seguinte.

## Entrar e montar

```bash
argvus-connect login
```

O comando mostra o endereço de login e o abre no navegador quando há uma tela disponível. O login termina em uma página servida em `127.0.0.1`. O comando aguarda o resultado. Um login que não termina sozinho é interrompido após cinco minutos.

Depois de entrar com sucesso, o Google Drive é montado em `~/Google Drive` quando `mount.automount` está ativado, que é o padrão. Você também pode montar e desmontar manualmente:

```bash
argvus-connect mount
argvus-connect unmount
```

## A pasta

- O ponto de montagem padrão é `~/Google Drive`. Defina `mount.path` na configuração para usar outro caminho absoluto. A pasta é criada quando não existe. Um diretório que não está vazio é recusado, porque os arquivos dentro de um ponto de montagem ficariam ocultos.
- Gravar na pasta falha com `Read-only file system`.
- Documentos, Planilhas, Apresentações e outros arquivos nativos do Google aparecem como arquivos de link `.desktop`, por exemplo `Plano.desktop`. Ao abrir um, o documento abre no navegador. Arquivos nativos sem link da web e arquivos na lixeira não são mostrados.
- Uma `/` no nome de um arquivo aparece como `／` (barra fullwidth). Quando duas entradas de uma mesma pasta têm o mesmo nome, a segunda recebe um número: `relatório (2).pdf`, ou `Fotos (2)` para uma pasta ou para um nome sem extensão. Os números se mantêm iguais entre reinícios.
- As alterações no Google Drive são verificadas a cada 60 segundos por padrão. **Procurar alterações** na janela ou na interface de terminal, ou `argvus-connect sync`, verifica agora.

## Interfaces

| Comando | Resultado |
|---|---|
| `argvus-connect` | Abre a janela GTK quando há uma tela disponível. Caso contrário, abre a interface de terminal. |
| `argvus-connect --gui` | Abre a janela GTK. A janela abre em `1380 × 840`, o tamanho da Central de Controle do ARGVUS; no ARGVUS ela flutua, centralizada na tela. |
| `argvus-connect --tui` | Abre a interface de terminal. Iniciada fora de um terminal, abre um por meio de `argvus tui-terminal` quando o ARGVUS está instalado. |
| `argvus-connect status [--json]` | Mostra a conta, a montagem, as atualizações e o cache. `--json` imprime o estado em JSON. |
| `argvus-connect configure` | Define o cliente do Google (`--client-id` com `--client-secret`, ou `--credentials-file`). |
| `argvus-connect login` | Entra no Google Drive e aguarda o resultado. |
| `argvus-connect logout` | Sai da conta. |
| `argvus-connect mount`, `unmount` | Monta ou desmonta a pasta. |
| `argvus-connect sync` | Verifica agora se há alterações no Google Drive. |
| `argvus-connect clear-cache` | Remove os blocos de arquivos baixados. |

`--gui` e `--tui` não podem ser usados juntos. Os mesmos comandos estão disponíveis como `argvus connect`, com os mesmos argumentos, por exemplo `argvus connect --tui` ou `argvus connect sync`.

A janela e a interface de terminal mostram o mesmo estado e oferecem as mesmas ações.

## Iniciar com a sessão

A janela e a interface de terminal oferecem **Iniciar com a sessão**, que ativa a unidade de usuário do systemd `argvus-connect.service`. Com ela ativada, a pasta é montada quando você entra na sessão. **Não iniciar com a sessão** desativa a unidade. Sem ela, o serviço em segundo plano é iniciado quando uma interface ou um comando precisa dele.

## Sair, desmontar e cache

- **Sair** desmonta a pasta, remove o login salvo do chaveiro e limpa o cache e o instantâneo do índice. O ARGVUS Connect não chama o Google para revogar a autorização.
- **Desmontar** remove a pasta do gerenciador de arquivos. Os arquivos continuam no Google Drive. Se um arquivo da pasta está aberto, a pasta é desvinculada imediatamente e o arquivo aberto continua sendo lido até ser fechado. Se a pasta ainda estiver no lugar, a desmontagem informa que há arquivos abertos: feche-os e desmonte de novo.
- **Limpar cache** apaga as cópias baixadas. Elas são baixadas de novo quando forem abertas.

O cache e o instantâneo do índice ficam em `$XDG_CACHE_HOME/argvus/connect` (padrão `~/.cache/argvus/connect`). O cache mantém até `cache.limit_mib` MiB de blocos de arquivos.

## Configuração

O arquivo de configuração é `$XDG_CONFIG_HOME/argvus/connect/config.toml` (padrão `~/.config/argvus/connect/config.toml`). Ele é privado (modo 0600) porque guarda o seu cliente OAuth. O serviço em segundo plano grava o arquivo; a janela, a interface de terminal e a linha de comando alteram a configuração por meio do serviço.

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

| Chave | Padrão | Significado |
|---|---|---|
| `google.client_id`, `google.client_secret` | vazio | Seu cliente OAuth (App para computador). |
| `mount.path` | `~/Google Drive` | Ponto de montagem. Deve ser um caminho absoluto. |
| `mount.automount` | `true` | Monta o drive quando o serviço inicia com uma conta conectada. |
| `cache.limit_mib` | `2048` | Espaço em disco para blocos de arquivos baixados, em MiB. O mínimo é 64. |
| `sync.poll_interval_seconds` | `60` | Segundos entre as verificações de alterações remotas. O mínimo é 15. |

O token de atualização não está neste arquivo. Ele fica guardado no serviço de chaveiro Secret Service, por exemplo o GNOME Keyring.

## Solução de problemas

- **"ARGVUS Connect has not completed the Google verification process. The app is currently being tested, and can only be accessed by developer-approved testers."** (Error 403: access_denied). A conta do Google escolhida no navegador não é um usuário de teste. Adicione-a em **Audience** > **Test users**, ou publique o app, e depois execute `argvus-connect login` novamente.
- **Sessão encerrada toda semana.** O app está no status **Testing**, e o Google expira o login após 7 dias. Entre de novo com `argvus-connect login`, ou publique o app (**Audience** > **Publish app**).
- **Aviso de que o Google não verificou o app.** Esperado para um app que você mesmo criou, inclusive em produção. Escolha **Advanced** e continue para uso próprio.
- **"Nenhum serviço de chaveiro está em execução".** Instale e inicie o `gnome-keyring` ou outro provedor Secret Service, e depois entre de novo. Se o chaveiro estiver bloqueado ("O chaveiro está bloqueado"), desbloqueie-o e tente novamente.
- **"Ainda há arquivos abertos em …", ou "Device or resource busy" ao desmontar.** Um programa está usando um arquivo da pasta. Feche-o e desmonte de novo.
- **"is not empty" ao montar.** A pasta de montagem já tem arquivos. Mova ou esvazie essa pasta, ou defina `mount.path` para outro diretório.
- **"Não foi possível acessar o Google Drive".** Verifique a conexão de rede e depois execute `argvus-connect sync`.
- **"Não é possível usar o cache".** Execute `argvus-connect clear-cache`. Se persistir, verifique o espaço livre em `$XDG_CACHE_HOME/argvus/connect`.
- **Logs do serviço.** Execute `journalctl --user -u argvus-connect.service`.
