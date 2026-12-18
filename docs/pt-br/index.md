---
title: ARGVUS Connect
description: Google Drive no desktop Linux, montado como uma pasta por meio do FUSE, com acesso de leitura e escrita.
---

# ARGVUS Connect

O ARGVUS Connect mostra o seu Google Drive como uma pasta no desktop Linux. A pasta é montada com FUSE3 e aceita alterações: você pode abrir e copiar arquivos dela, copiar arquivos novos para ela, editar e sobrescrever arquivos, criar pastas, renomear e mover arquivos e pastas, e excluí-los. As alterações vão direto para o Google Drive. Excluir envia o item para a lixeira do Google Drive. Não há cópia offline nem sincronização em duas vias: alterações feitas em outro lugar aparecem na pasta após a verificação periódica.

O ARGVUS Connect é um projeto independente e opcional. Ele não precisa do desktop ARGVUS, mas funciona com ele: quando o `argvus` está instalado, `argvus connect` inicia o ARGVUS Connect e ele segue o tema e o idioma do ARGVUS.

```bash
argvus-connect                  # the interface chosen in ARGVUS, or the window
argvus-connect --gui            # window
argvus-connect --tui            # terminal interface
argvus-connect status
argvus connect status           # same command through the ARGVUS CLI
```

## Limitações

- O Google Fotos não é suportado. Desde 31 de março de 2025, a API da Biblioteca do Google Fotos só dá acesso às mídias criadas pelo próprio aplicativo, então uma biblioteca inteira de fotos não pode ser montada.
- Documentos, Planilhas e Apresentações do Google aparecem como arquivos de link que abrem no navegador (veja a seção sobre a pasta abaixo). Podem ser renomeados, movidos e enviados para a lixeira, mas o conteúdo não pode ser editado pela pasta.
- Um programa que reescreve bytes já enviados ao Google Drive, em um arquivo maior que 8 MiB gravado sequencialmente, recebe um erro de E/S.
- `fsync` não força o envio. O envio acontece quando o programa fecha o arquivo.
- Alterações de permissões e de proprietário (`chmod`, `chown`) são aceitas, mas ignoradas, porque o Google Drive não as guarda.
- Se a pasta for desmontada enquanto um arquivo ainda está sendo gravado, as últimas alterações desse arquivo são perdidas.
- Não há acesso offline às alterações nem sincronização em duas vias.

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
4. Vá em **Data Access** > **Add or remove scopes**, adicione `https://www.googleapis.com/auth/drive` (aparece como Google Drive API, `.../auth/drive`) e depois escolha **Update** e **Save**. É um escopo restrito. Ele dá ao ARGVUS Connect acesso de leitura e escrita aos arquivos do seu Google Drive. Se a lista já tiver `https://www.googleapis.com/auth/drive.readonly`, pode mantê-lo; o escopo completo é o que permite alterações.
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

As contas conectadas antes do suporte à escrita têm apenas acesso de leitura. A pasta continua somente leitura, e a linha **Acesso** mostra **Somente leitura** com uma segunda linha "Entre de novo e permita alterar seus arquivos" (`argvus-connect status` imprime essa linha abaixo do valor). A janela e a interface de terminal voltam a oferecer **Sign in**. Adicione o escopo `https://www.googleapis.com/auth/drive` em **Data Access** (passo 4 acima) e entre de novo para ativar a escrita.

Entrar de novo com a **mesma** conta (por exemplo, para permitir alterações) mantém a lista de arquivos e o cache. A pasta é montada de novo com a nova permissão se estava montada antes ou se `mount.automount` estiver ativado, que é o padrão. Entrar com **outra** conta substitui tudo.

## A pasta

- O ponto de montagem padrão é `~/Google Drive`. Defina `mount.path` na configuração para usar outro caminho absoluto. A pasta é criada quando não existe. Um diretório que não está vazio é recusado, porque os arquivos dentro de um ponto de montagem ficariam ocultos.
- Documentos, Planilhas, Apresentações e outros arquivos nativos do Google aparecem como arquivos de link `.desktop`, por exemplo `Plano.desktop`. Ao abrir um, o documento abre no navegador. Arquivos nativos sem link da web e arquivos na lixeira não são mostrados.
- Uma `/` no nome de um arquivo aparece como `／` (barra fullwidth). Quando duas entradas de uma mesma pasta têm o mesmo nome, a segunda recebe um número: `relatório (2).pdf`, ou `Fotos (2)` para uma pasta ou para um nome sem extensão. Os números se mantêm iguais entre reinícios.
- As alterações no Google Drive são verificadas a cada 60 segundos por padrão. **Procurar alterações** na janela ou na interface de terminal, ou `argvus-connect sync`, verifica agora.

### Gravar na pasta

- Você pode criar pastas, copiar arquivos novos para a pasta, sobrescrever ou editar arquivos existentes, renomear e mover arquivos e pastas (inclusive entre pastas), e excluir arquivos e pastas vazias.
- Excluir envia o item para a **lixeira do Google Drive**, de onde ele pode ser recuperado. Renomear um arquivo sobre outro existente move o arquivo substituído para a lixeira.
- Uma pasta que não está vazia não pode ser removida. O programa recebe `Directory not empty`; esvazie a pasta primeiro.
- Os envios não são guardados como cópia local. Um arquivo gravado do início ao fim (por exemplo com `cp`, `rsync` ou um gerenciador de arquivos) é enviado ao Google Drive em partes de 8 MiB enquanto é gravado, usando apenas memória; arquivos de até 8 MiB ficam na memória até serem fechados. Somente quando um programa grava fora de ordem ou edita um arquivo existente no lugar, o conteúdo é guardado em um arquivo temporário anônimo, em `~/.cache/argvus/connect/uploads`, até o envio terminar. O arquivo não tem nome e é removido automaticamente, mesmo após uma falha.
- O envio é concluído quando o programa fecha o arquivo. Os erros são informados ao programa no fechamento: se o armazenamento do Google Drive estiver cheio aparece `No space left on device`, e se a permissão for perdida aparece `Permission denied`.
- O espaço livre mostrado por `df` e pelos gerenciadores de arquivos é a cota de armazenamento do Google Drive.
- Se o Google Drive recusar uma alteração, o status mostra o problema "Uma alteração na pasta não chegou ao Google Drive: …", com o motivo.

## Interfaces

| Comando | Resultado |
|---|---|
| `argvus-connect` | Abre a interface escolhida no ARGVUS (veja a seção abaixo). Sem essa escolha, abre a janela GTK quando há uma tela disponível, e a interface de terminal caso contrário. |
| `argvus-connect --gui` | Abre a janela GTK. A janela abre em `1380 × 840`, o tamanho da Central de Controle do ARGVUS; no ARGVUS ela flutua, centralizada na tela. |
| `argvus-connect --tui` | Abre a interface de terminal. Iniciada fora de um terminal, abre um por meio de `argvus tui-terminal` quando o ARGVUS está instalado. |
| `argvus-connect status [--json]` | Mostra a conta, a montagem, o acesso, as atualizações e o cache. `--json` imprime o estado em JSON. |
| `argvus-connect configure` | Define o cliente do Google (`--client-id` com `--client-secret`, ou `--credentials-file`). |
| `argvus-connect login` | Entra no Google Drive e aguarda o resultado. |
| `argvus-connect logout` | Sai da conta. |
| `argvus-connect mount`, `unmount` | Monta ou desmonta a pasta. |
| `argvus-connect sync` | Verifica agora se há alterações no Google Drive. |
| `argvus-connect clear-cache` | Remove os blocos de arquivos baixados. |

`--gui` e `--tui` não podem ser usados juntos. Os mesmos comandos estão disponíveis como `argvus connect`, com os mesmos argumentos, por exemplo `argvus connect --tui` ou `argvus connect sync`.

Apenas uma janela do ARGVUS Connect é executada por vez. `argvus-connect --gui` foca a janela que já está aberta em vez de abrir outra: no Hyprland a janela vai para a frente e o Hyprland muda para o workspace dela. Fora do Hyprland, uma segunda abertura é repassada à janela em execução. `--tui` iniciado fora de um terminal, por exemplo por um menu ou atalho de teclado, foca a janela de terminal já aberta do ARGVUS Connect; se não houver, abre uma nova, e um arquivo de trava `argvus-connect-tui.lock` em `$XDG_RUNTIME_DIR` impede que duas aberturas rápidas abram duas janelas. Fora do Hyprland, uma janela de terminal aberta não é detectada, então uma abertura posterior abre outra. `--tui` iniciado dentro de um terminal roda nesse terminal e não é verificado.

A janela e a interface de terminal mostram o mesmo estado e oferecem as mesmas ações. O estado inclui uma linha **Acesso** com o valor "Leitura e escrita" ou "Somente leitura". Um login somente leitura que precisa de um novo login mostra "Somente leitura" com a segunda linha "Entre de novo e permita alterar seus arquivos".

### Escolher a interface

Sem `--gui` ou `--tui`, `argvus-connect` (e `argvus connect`) abre a interface escolhida em ARGVUS Control Center > Appearance > Application Style > Application Interfaces > ARGVUS Connect. A escolha é salva como `gui` ou `tui` em `/appearance/application_interfaces/connect`, e o padrão é a janela. No modo de janela flutuante do ARGVUS, a janela sempre abre, porque esse modo não permite aplicativos de terminal. Sem tela, a interface de terminal abre. Sem o ARGVUS instalado, a janela abre quando há uma tela. `--gui` e `--tui` sempre têm prioridade sobre a escolha.

### Layout

A janela e a interface de terminal usam o mesmo layout:

Abaixo do cabeçalho, um título resume o estado.
À esquerda, a seção **Conexão** (Conta, Pasta, Acesso) e a seção **Atividade e cache** (Atualizações, e Cache com uma barra de uso).
À direita, a seção **Ações**, uma grade de cartões. A primeira ação ocupa toda a largura, e as demais aparecem duas por linha.
Abaixo, a seção **Configuração** (Iniciar com a sessão, Configurar cliente do Google) e **Sair** sozinho, em vermelho.

As quatro teclas de seta movem entre os cartões; a interface de terminal também aceita `h`, `j`, `k` e `l`. Enter executa o cartão escolhido, F5 atualiza e Esc fecha. Terminais estreitos mostram o estado acima das ações. Terminais curtos ocultam as descrições dos cartões e rolam para manter o cartão escolhido visível.

## Iniciar com a sessão

A janela e a interface de terminal oferecem **Iniciar com a sessão**, que ativa a unidade de usuário do systemd `argvus-connect.service`. Com ela ativada, a pasta é montada quando você entra na sessão. **Não iniciar com a sessão** desativa a unidade. Sem ela, o serviço em segundo plano é iniciado quando uma interface ou um comando precisa dele.

## Sair, desmontar e cache

- **Sair** desmonta a pasta, remove o login salvo do chaveiro e limpa o cache e o instantâneo do índice. O ARGVUS Connect não chama o Google para revogar a autorização.
- **Desmontar** remove a pasta do gerenciador de arquivos. Os arquivos continuam no Google Drive. Se um arquivo da pasta está aberto, a pasta é desvinculada imediatamente e o arquivo aberto continua sendo lido até ser fechado. Se a pasta ainda estiver no lugar, a desmontagem informa que há arquivos abertos: feche-os e desmonte de novo. Um arquivo que ainda está sendo gravado perde as últimas alterações ao ser desmontado.
- **Limpar cache** apaga as cópias baixadas. Elas são baixadas de novo quando forem abertas.

O cache e o instantâneo do índice ficam em `$XDG_CACHE_HOME/argvus/connect` (padrão `~/.cache/argvus/connect`). O cache mantém até `cache.limit_mib` MiB de blocos de arquivos. Os envios em andamento que precisam de um arquivo temporário são guardados na subpasta `uploads` do mesmo diretório.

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
read_only = false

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
| `mount.read_only` | `false` | `true` mantém a pasta somente leitura, mesmo que a conta tenha permissão de escrita. |
| `cache.limit_mib` | `2048` | Espaço em disco para blocos de arquivos baixados, em MiB. O mínimo é 64. |
| `sync.poll_interval_seconds` | `60` | Segundos entre as verificações de alterações remotas. O mínimo é 15. |

O token de atualização não está neste arquivo. Ele fica guardado no serviço de chaveiro Secret Service, por exemplo o GNOME Keyring.

## Solução de problemas

- **"ARGVUS Connect has not completed the Google verification process. The app is currently being tested, and can only be accessed by developer-approved testers."** (Error 403: access_denied). A conta do Google escolhida no navegador não é um usuário de teste. Adicione-a em **Audience** > **Test users**, ou publique o app, e depois execute `argvus-connect login` novamente.
- **Sessão encerrada toda semana.** O app está no status **Testing**, e o Google expira o login após 7 dias. Entre de novo com `argvus-connect login`, ou publique o app (**Audience** > **Publish app**).
- **Aviso de que o Google não verificou o app.** Esperado para um app que você mesmo criou, inclusive em produção. Escolha **Advanced** e continue para uso próprio.
- **A gravação falha com "Read-only file system".** A conta foi conectada apenas com permissão de leitura, ou `mount.read_only` está `true`. Entre de novo com `argvus-connect login` e permita alterar seus arquivos, ou defina `read_only = false` na seção `[mount]`. `argvus-connect status` mostra a linha Acesso.
- **A pasta aparece vazia em todos os programas** (Nautilus, yazi, superfile, `ls`). O serviço não está montado. Normalmente não está configurado (o status diz "Nenhum cliente do Google configurado", ou `~/.config/argvus/connect/config.toml` não existe) ou você não entrou na conta. Execute `argvus-connect status`. Configure o cliente com `argvus-connect configure --credentials-file <arquivo>` e depois execute `argvus-connect login`. Gerenciadores de arquivos de terminal como yazi e superfile funcionam com a pasta como com qualquer outro diretório.
- **"No space left on device" ao copiar ou salvar.** O armazenamento do Google Drive está cheio. Libere espaço no Google Drive ou esvazie a lixeira, e depois copie o arquivo de novo.
- **"Permission denied" ao gravar.** O login não permite mais alterações. Execute `argvus-connect login` novamente.
- **O Google mostra uma caixa de seleção para cada permissão durante o login.** Marque a permissão que permite ao ARGVUS Connect ver, editar, criar e excluir seus arquivos do Google Drive. Caso contrário, **Acesso** continua em **Somente leitura**. Execute `argvus-connect login` de novo depois de marcar.
- **"A change in the folder did not reach Google Drive: …" (uma alteração na pasta não chegou ao Google Drive).** O Google Drive recusou uma alteração feita na pasta. A mensagem informa o motivo. Corrija-o e faça a alteração de novo.
- **"Directory not empty" ao remover uma pasta.** Somente pastas vazias podem ser removidas. Remova primeiro os arquivos que ela contém.
- **"Ainda há arquivos abertos em …", ou "Device or resource busy" ao desmontar.** Um programa está usando um arquivo da pasta. Feche-o e desmonte de novo.
- **"is not empty" ao montar.** A pasta de montagem já tem arquivos. Mova ou esvazie essa pasta, ou defina `mount.path` para outro diretório.
- **"Não foi possível acessar o Google Drive".** Verifique a conexão de rede e depois execute `argvus-connect sync`.
- **"Não é possível usar o cache".** Execute `argvus-connect clear-cache`. Se persistir, verifique o espaço livre em `$XDG_CACHE_HOME/argvus/connect`.
- **Logs do serviço.** Execute `journalctl --user -u argvus-connect.service`.
