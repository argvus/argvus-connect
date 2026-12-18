---
title: ARGVUS Connect
description: Google Drive no ambiente de trabalho Linux, montado como uma pasta com acesso de leitura e escrita através do FUSE.
---

# ARGVUS Connect

O ARGVUS Connect mostra o seu Google Drive como uma pasta no ambiente de trabalho Linux. A pasta é montada com FUSE3 e aceita alterações: pode abrir e copiar ficheiros dela, copiar ficheiros novos para lá, editar e substituir ficheiros, criar pastas, mudar o nome e mover ficheiros e pastas, e eliminá-los. As alterações seguem diretamente para o Google Drive. Eliminar envia o item para o lixo do Google Drive. Não existe cópia offline nem sincronização bidirecional: as alterações feitas noutro lugar aparecem na pasta após a verificação periódica.

O ARGVUS Connect é um projeto independente e opcional. Não precisa do ambiente de trabalho ARGVUS, mas funciona com ele: quando o `argvus` está instalado, `argvus connect` inicia o ARGVUS Connect e ele segue o tema e o idioma do ARGVUS.

```bash
argvus-connect                  # the interface chosen in ARGVUS, or the window
argvus-connect --gui            # window
argvus-connect --tui            # terminal interface
argvus-connect status
argvus connect status           # same command through the ARGVUS CLI
```

## Limitações

- O Google Fotos não é suportado. Desde 31 de março de 2025, a API da Biblioteca do Google Fotos só dá acesso aos conteúdos criados pela própria aplicação, pelo que uma biblioteca de fotos inteira não pode ser montada.
- Os Documentos, Folhas de Cálculo e Apresentações do Google aparecem como ficheiros de ligação que abrem no navegador (veja a secção sobre a pasta abaixo). Podem ser renomeados, movidos e eliminados para o lixo, mas o conteúdo não pode ser editado através da pasta.
- Um programa que reescreve bytes já enviados para o Google Drive, num ficheiro com mais de 8 MiB escrito sequencialmente, recebe um erro de E/S.
- `fsync` não força o envio. O envio acontece quando o programa fecha o ficheiro.
- As alterações de permissões e de proprietário (`chmod`, `chown`) são aceites, mas ignoradas, porque o Google Drive não as guarda.
- Se a pasta for desmontada enquanto um ficheiro ainda está a ser escrito, perdem-se as últimas alterações desse ficheiro.
- Não há acesso offline às alterações nem sincronização bidirecional.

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
4. Aceda a **Data Access** > **Add or remove scopes**, adicione `https://www.googleapis.com/auth/drive` (aparece como Google Drive API, `.../auth/drive`) e, depois, escolha **Update** e **Save**. É um âmbito restrito. Dá ao ARGVUS Connect acesso de leitura e escrita aos ficheiros do seu Google Drive. Se a lista já incluir `https://www.googleapis.com/auth/drive.readonly`, pode mantê-lo; o âmbito completo é o que permite alterações.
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

As contas que iniciaram sessão antes do suporte à escrita têm apenas acesso de leitura. A pasta continua só de leitura, e a linha **Acesso** mostra **Só de leitura** com uma segunda linha "Inicie sessão de novo e permita alterar os seus ficheiros" (`argvus-connect status` imprime essa linha abaixo do valor). A janela e a interface de terminal voltam a oferecer **Sign in**. Acrescente o âmbito `https://www.googleapis.com/auth/drive` em **Data Access** (passo 4 acima) e inicie sessão de novo para ativar a escrita.

Iniciar sessão de novo com a **mesma** conta (por exemplo, para permitir alterações) mantém a lista de ficheiros e a cache. A pasta volta a ser montada com a nova permissão se estava montada antes ou se `mount.automount` estiver ativo, que é o predefinido. Iniciar sessão com **outra** conta substitui tudo.

## A pasta

- O ponto de montagem predefinido é `~/Google Drive`. Defina `mount.path` na configuração para usar outro caminho absoluto. A pasta é criada quando não existe. Um diretório que não está vazio é recusado, porque os ficheiros por baixo de um ponto de montagem ficariam ocultos.
- Os Documentos, Folhas de Cálculo, Apresentações e outros ficheiros nativos do Google aparecem como ficheiros de ligação `.desktop`, por exemplo `Plano.desktop`. Ao abrir um, o documento abre no navegador. Ficheiros nativos sem ligação web, e ficheiros no lixo, não são mostrados.
- Uma `/` no nome de um ficheiro aparece como `／` (barra de largura total). Quando duas entradas da mesma pasta têm o mesmo nome, a segunda recebe um número: `relatório (2).pdf`, ou `Fotos (2)` para uma pasta ou para um nome sem extensão. Os números mantêm-se iguais entre reinícios.
- As alterações no Google Drive são verificadas a cada 60 segundos por predefinição. **Procurar alterações** na janela ou na interface de terminal, ou `argvus-connect sync`, verifica agora.

### Escrever na pasta

- Pode criar pastas, copiar ficheiros novos para a pasta, substituir ou editar ficheiros existentes, mudar o nome e mover ficheiros e pastas (também entre pastas), e eliminar ficheiros e pastas vazias.
- Eliminar envia o item para o **lixo do Google Drive**, de onde pode ser recuperado. Mudar o nome de um ficheiro para o de outro existente move o ficheiro substituído para o lixo.
- Uma pasta que não está vazia não pode ser removida. O programa recebe `Directory not empty`; esvazie primeiro a pasta.
- Os envios não ficam guardados como cópia local. Um ficheiro escrito do início ao fim (por exemplo com `cp`, `rsync` ou um gestor de ficheiros) é enviado para o Google Drive em partes de 8 MiB enquanto é escrito, usando apenas memória; os ficheiros até 8 MiB ficam em memória até serem fechados. Só quando um programa escreve fora de ordem ou edita um ficheiro existente no lugar é que o conteúdo fica guardado num ficheiro temporário anónimo, em `~/.cache/argvus/connect/uploads`, até o envio terminar. O ficheiro não tem nome e é removido automaticamente, mesmo após uma falha.
- O envio fica concluído quando o programa fecha o ficheiro. Os erros são comunicados ao programa ao fechar: se o armazenamento do Google Drive estiver cheio aparece `No space left on device`, e se a permissão for perdida aparece `Permission denied`.
- O espaço livre mostrado por `df` e pelos gestores de ficheiros é a quota de armazenamento do Google Drive.
- Se o Google Drive recusar uma alteração, o estado mostra o problema "Uma alteração na pasta não chegou ao Google Drive: …", com o motivo.

## Interfaces

| Comando | Resultado |
|---|---|
| `argvus-connect` | Abre a interface escolhida no ARGVUS (veja a secção abaixo). Sem essa escolha, abre a janela GTK quando existe um ecrã disponível, e a interface de terminal caso contrário. |
| `argvus-connect --gui` | Abre a janela GTK. A janela abre em `1380 × 840`, o tamanho do Control Center do ARGVUS; no ARGVUS flutua, centrada no ecrã. |
| `argvus-connect --tui` | Abre a interface de terminal. Iniciada fora de um terminal, abre um através de `argvus tui-terminal` quando o ARGVUS está instalado. |
| `argvus-connect status [--json]` | Mostra a conta, a montagem, o acesso, as atualizações e a cache. `--json` imprime o estado em JSON. |
| `argvus-connect configure` | Define o cliente Google (`--client-id` com `--client-secret`, ou `--credentials-file`). |
| `argvus-connect login` | Inicia sessão no Google Drive e aguarda o resultado. |
| `argvus-connect logout` | Termina a sessão. |
| `argvus-connect mount`, `unmount` | Monta ou desmonta a pasta. |
| `argvus-connect sync` | Verifica agora se há alterações no Google Drive. |
| `argvus-connect clear-cache` | Remove os blocos de ficheiros transferidos. |

`--gui` e `--tui` não podem ser combinados. Os mesmos comandos estão disponíveis como `argvus connect`, com os mesmos argumentos, por exemplo `argvus connect --tui` ou `argvus connect sync`.

Só é executada uma janela do ARGVUS Connect de cada vez. `argvus-connect --gui` foca a janela que já está aberta em vez de abrir outra: no Hyprland, a janela passa para a frente e o Hyprland muda para o espaço de trabalho dela. Fora do Hyprland, um segundo arranque é entregue à janela em execução. `--tui` iniciado fora de um terminal, por exemplo a partir de um menu ou de um atalho de teclado, foca a janela de terminal já aberta do ARGVUS Connect; se não existir, abre uma nova, e um ficheiro de bloqueio `argvus-connect-tui.lock` em `$XDG_RUNTIME_DIR` impede que dois arranques rápidos abram duas janelas. Fora do Hyprland, uma janela de terminal aberta não é detetada, pelo que um arranque posterior abre outra. `--tui` iniciado dentro de um terminal executa-se nesse terminal e não é verificado.

A janela e a interface de terminal mostram o mesmo estado e oferecem as mesmas ações. O estado inclui uma linha **Acesso** com o valor "Leitura e escrita" ou "Só de leitura". Um início de sessão só de leitura que precisa de novo início de sessão mostra "Só de leitura" com a segunda linha "Inicie sessão de novo e permita alterar os seus ficheiros".

### Escolher a interface

Sem `--gui` ou `--tui`, `argvus-connect` (e `argvus connect`) abre a interface escolhida em ARGVUS Control Center > Appearance > Application Style > Application Interfaces > ARGVUS Connect. A escolha fica guardada como `gui` ou `tui` em `/appearance/application_interfaces/connect`, e o predefinido é a janela. No modo de janela flutuante do ARGVUS, a janela abre sempre, porque esse modo não permite aplicações de terminal. Sem ecrã, abre a interface de terminal. Sem o ARGVUS instalado, a janela abre quando existe um ecrã. `--gui` e `--tui` têm sempre prioridade sobre a escolha.

### Esquema

A janela e a interface de terminal usam o mesmo esquema:

Por baixo do cabeçalho, um título resume o estado.
À esquerda, a secção **Ligação** (Conta, Pasta, Acesso) e a secção **Atividade e cache** (Atualizações, e Cache com uma barra de utilização).
À direita, a secção **Ações**, uma grelha de cartões. A primeira ação ocupa toda a largura, e as restantes aparecem duas por linha.
Em baixo, a secção **Configuração** (Iniciar com a sessão, Configurar cliente Google) e **Terminar sessão** sozinho, a vermelho.

As quatro teclas de seta movem-se entre os cartões; a interface de terminal aceita também `h`, `j`, `k` e `l`. Enter executa o cartão escolhido, F5 atualiza e Esc fecha. Os terminais estreitos mostram o estado acima das ações. Os terminais curtos ocultam as descrições dos cartões e deslocam-se para manter visível o cartão escolhido.

## Iniciar com a sessão

A janela e a interface de terminal oferecem **Iniciar com a sessão**, que ativa a unidade de utilizador do systemd `argvus-connect.service`. Com ela ativa, a pasta é montada quando inicia sessão. **Não iniciar com a sessão** desativa a unidade. Sem ela, o serviço em segundo plano arranca quando uma interface ou um comando o precisa.

## Terminar sessão, desmontar e cache

- **Terminar sessão** desmonta a pasta, remove o início de sessão guardado no porta-chaves e limpa a cache e o instantâneo do índice. O ARGVUS Connect não pede ao Google que revogue a autorização.
- **Desmontar** remove a pasta do gestor de ficheiros. Os ficheiros continuam no Google Drive. Se um ficheiro da pasta estiver aberto, a pasta é desligada de imediato e o ficheiro aberto continua a ser lido até ser fechado. Se a pasta ainda estiver no lugar, a desmontagem indica que há ficheiros abertos: feche-os e desmonte novamente. Um ficheiro que ainda está a ser escrito perde as últimas alterações ao ser desmontado.
- **Limpar cache** apaga as cópias transferidas. Voltam a ser transferidas quando forem abertas.

A cache e o instantâneo do índice ficam em `$XDG_CACHE_HOME/argvus/connect` (predefinido `~/.cache/argvus/connect`). A cache guarda até `cache.limit_mib` MiB de blocos de ficheiros. Os envios em curso que precisam de um ficheiro temporário ficam guardados na subpasta `uploads` desse mesmo diretório.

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
read_only = false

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
| `mount.read_only` | `false` | `true` mantém a pasta só de leitura, mesmo que a conta tenha permissão de escrita. |
| `cache.limit_mib` | `2048` | Espaço em disco para os blocos de ficheiros transferidos, em MiB. O mínimo é 64. |
| `sync.poll_interval_seconds` | `60` | Segundos entre verificações de alterações remotas. O mínimo é 15. |

O token de atualização não está neste ficheiro. Fica guardado no porta-chaves Secret Service, por exemplo o GNOME Keyring.

## Resolução de problemas

- **"ARGVUS Connect has not completed the Google verification process. The app is currently being tested, and can only be accessed by developer-approved testers."** (Error 403: access_denied). A conta Google escolhida no navegador não é um utilizador de teste. Adicione-a em **Audience** > **Test users**, ou publique a aplicação, e depois execute novamente `argvus-connect login`.
- **Sessão terminada todas as semanas.** A aplicação está no estado **Testing**, e o Google expira o início de sessão ao fim de 7 dias. Inicie sessão novamente com `argvus-connect login`, ou publique a aplicação (**Audience** > **Publish app**).
- **Aviso de que o Google não verificou a aplicação.** Esperado para uma aplicação que criou para si, inclusive em produção. Escolha **Advanced** e continue para uso próprio.
- **A escrita falha com "Read-only file system".** A conta foi iniciada apenas com permissão de leitura, ou `mount.read_only` está `true`. Inicie sessão novamente com `argvus-connect login` e permita alterar os seus ficheiros, ou defina `read_only = false` na secção `[mount]`. `argvus-connect status` mostra a linha Acesso.
- **A pasta aparece vazia em todos os programas** (Nautilus, yazi, superfile, `ls`). O serviço não está montado. Normalmente não está configurado (o estado diz "Nenhum cliente Google configurado", ou falta `~/.config/argvus/connect/config.toml`) ou não iniciou sessão. Execute `argvus-connect status`. Configure o cliente com `argvus-connect configure --credentials-file <ficheiro>` e depois execute `argvus-connect login`. Os gestores de ficheiros de terminal, como yazi e superfile, trabalham com a pasta como com qualquer outro diretório.
- **"No space left on device" ao copiar ou guardar.** O armazenamento do Google Drive está cheio. Liberte espaço no Google Drive ou esvazie o lixo, e depois copie o ficheiro novamente.
- **"Permission denied" ao escrever.** O início de sessão já não permite alterações. Execute `argvus-connect login` novamente.
- **O Google mostra uma caixa de verificação para cada permissão durante o início de sessão.** Marque a permissão que permite ao ARGVUS Connect ver, editar, criar e eliminar os seus ficheiros do Google Drive. Caso contrário, **Acesso** continua em **Só de leitura**. Execute `argvus-connect login` de novo depois de marcar.
- **"A change in the folder did not reach Google Drive: …" (uma alteração na pasta não chegou ao Google Drive).** O Google Drive recusou uma alteração feita na pasta. A mensagem indica o motivo. Corrija-o e repita a alteração.
- **"Directory not empty" ao remover uma pasta.** Só podem ser removidas pastas vazias. Remova primeiro os ficheiros que ela contém.
- **"Ainda há ficheiros abertos em …", ou "Device or resource busy" ao desmontar.** Um programa está a usar um ficheiro da pasta. Feche-o e desmonte novamente.
- **"is not empty" ao montar.** A pasta de montagem já tem ficheiros. Mova ou esvazie essa pasta, ou defina `mount.path` para outro diretório.
- **"Não é possível aceder ao Google Drive".** Verifique a ligação de rede e depois execute `argvus-connect sync`.
- **"Não é possível usar a cache".** Execute `argvus-connect clear-cache`. Se persistir, verifique o espaço livre em `$XDG_CACHE_HOME/argvus/connect`.
- **Registos do serviço.** Execute `journalctl --user -u argvus-connect.service`.
