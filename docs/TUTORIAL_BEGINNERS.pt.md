# Tutorial para iniciantes

🌐 [English](TUTORIAL_BEGINNERS.md) · [Español](TUTORIAL_BEGINNERS.es.md) · [Português](TUTORIAL_BEGINNERS.pt.md) · [Français](TUTORIAL_BEGINNERS.fr.md) · [Deutsch](TUTORIAL_BEGINNERS.de.md) · [Italiano](TUTORIAL_BEGINNERS.it.md) · [Русский](TUTORIAL_BEGINNERS.ru.md) · [简体中文](TUTORIAL_BEGINNERS.zh.md) · [日本語](TUTORIAL_BEGINNERS.ja.md) · [한국어](TUTORIAL_BEGINNERS.ko.md)

Sua primeira interface com o Lienzo UI e sua primeira exportação para o Unity. Não precisa saber programar.

## 1. Instalar e abrir

1. Baixe `LienzoUI-windows.zip` nas releases do GitHub ou no itch.io.
2. Descompacte o arquivo e abra `lienzo-ui.exe`.
3. Na primeira vez, o **tutorial** se abre (este mesmo conteúdo, dentro do app). Ao terminá-lo, ou com «Pular e ir ao editor», o editor se abre. Para vê-lo novamente: botão **Tutorial** na barra superior ou **F1**.

Para usar o app em português: botão **Acessibilidade** › **Idioma** › Português.

![Tutorial dentro do app](images/tutorial.png)

## 2. A tela

| Área | O que há |
|---|---|
| Barra superior | Arquivo, Editar, Ver, Tela, **Testar**, nome do design, **Acessibilidade**, **Revisar**, **Temas**, **Tutorial**, **Salvar**, **Código…**, **Exportar para Unity** |
| Barra esquerda | **Hierarquia** (camadas), **Elementos**, **Modelos**, **Texto**, **Imagens**, **Plugins**, **Comunidade** |
| Centro | A tela: a tela do seu jogo (1920 × 1080 por padrão) |
| Direita | O **Inspetor**: propriedades da seleção |

![Editor](images/editor.png)

## 3. Comece com um modelo

Em **Modelos**, escolha um dos 15 layouts: Menu principal, HUD de jogo, Janela de diálogo, Configurações, Inventário, Menu de pausa, Fim de jogo, Seleção de fase, Tela de carregamento, Diálogo de personagem, Classificação ou Seleção de personagem. Tudo o que ele traz pode ser alterado, e Ctrl+Z desfaz a alteração. Para começar do zero: «Em branco». Duas delas têm estilo pixel art: HUD de RPG pixel art e Menu principal pixel art.

## 4. Edite

- Arraste elementos de **Elementos** para a tela. Em **Componentes prontos** há botões, barras de vida e mana, cartões, insígnias e slots de inventário.
- **Texto** traz estilos de título e peças de HUD: placar, temporizador, moedas, números de dano, combo, nível e legendas.
- Clique seleciona; arrastar move; os cantos mudam o tamanho; a alça superior gira.
- Dê um duplo clique em um texto para digitar.
- No **Inspetor**, altere cores, bordas, sombras, fontes e âncoras.

| Atalho | Ação |
|---|---|
| Ctrl+Z / Ctrl+Y | Desfazer / refazer |
| Ctrl+D / Del | Duplicar / excluir |
| Ctrl+G / Ctrl+Shift+G | Agrupar / desagrupar |
| Setas (Shift) | Mover 1 px (10 px) |
| Ctrl+S | Salvar |
| F5 | Testar |
| Ctrl+E | Exportar para Unity |
| F1 | Tutorial |

## 5. Teste

Clique em **Testar** (F5): a interface fica interativa e você pode escolher outras telas (celular, 4:3, ultrawide) para ver como ela se adapta. Esc sai do modo de teste e o design volta a ficar como estava antes do teste.

## 6. Revise

Clique em **Revisar** na barra superior. Ele avisa sobre fonte pequena demais para ler, baixo contraste, botões pequenos demais para tocar, elementos fora da página, nomes repetidos e imagens ausentes. Clique em um aviso para selecionar esse elemento e corrigi-lo.

## 7. Exporte para o Unity

1. Clique em **Exportar para Unity** (Ctrl+E). Na primeira vez, escolha a pasta do seu projeto (a que contém `Assets`).
2. Volte ao Unity: o design aparece como um prefab em `Assets/EditorGUI/Prefabs`.
3. Arraste-o para a cena ou use o menu **Tools › Lienzo UI › Import design into scene…**.

Sempre que você exportar novamente, o Unity atualiza o prefab sozinho.

### Exportar para Unreal Engine ou Godot

O mesmo botão Exportar (Ctrl+E) funciona com Unreal Engine e Godot: escolha a pasta do projeto e o Lienzo UI detecta o motor.

• Unreal Engine 5.8: escolha a pasta com o .uproject. O Lienzo UI grava o design em LienzoUI/ e instala o plugin gratuito UI Canvas. Quando o editor da Unreal abrir, ele cria um Widget Blueprint (WBP_…) em /Game/UICanvas/Widgets.
• Godot 4: escolha a pasta com project.godot. O Lienzo UI grava uma cena de nós Control e seu GDScript em res://lienzo_ui/. Abra o .tscn ou instancie-o no seu jogo.
• Código… mostra a cena e o script do Godot antes de exportar.

Guias: docs/UNREAL.md e docs/GODOT.md.

## Imagens incluídas

A aba Imagens na barra à esquerda traz arte pronta para usar, sem precisar de arquivos:

- Os chips no topo filtram por Suas imagens, Planos de fundo, Molduras, Botões, Ícones, Pixel art e Gradientes. A busca encontra por nome ou tag.
- Clique em um item para adicioná-lo ou arraste-o para o canvas. Molduras e botões vêm com a borda 9-slice, então esticam sem deformar os cantos. Os planos de fundo ficam atrás de tudo.
- A imagem é copiada para a sua biblioteca na primeira vez que você a usa e é exportada para o Unity junto com o design.
- Com os sprites de pixel art, marque “Pixel art” no Inspetor do canvas (sem nada selecionado) para que fiquem nítidos.

## Telas verticais

Celulares costumam ser usados na vertical. O Lienzo UI guarda um segundo layout para isso, sem mexer no primeiro:

- Troque a visualização com os botões Paisagem / Retrato da barra superior.
- Sem nada selecionado, abra “Layout vertical” no Inspetor e clique em “Criar layout vertical”. Os elementos começam onde estão na horizontal.
- Na visualização vertical, o que você mover ou redimensionar altera só o layout vertical. Clique direito em um elemento › “Voltar ao horizontal” desfaz uma alteração.
- A exportação leva os dois layouts: no Unity o prefab muda sozinho para o vertical quando a tela é mais alta do que larga.

Cada modelo já vem com o próprio layout vertical: aplique um modelo e pressione Retrato para vê-lo pensado para celulares (1080 × 1920).

## Importar do Unity

Já tem uma interface no Unity? Traga-a para o Lienzo UI:

- Arquivo › Importar do Unity…
- Escolha um prefab de uGUI (.prefab) ou um design que o Lienzo UI exportou antes (Assets/EditorGUI/Designs/….json).
- Ele abre como um design novo, sem salvar: salve-o como projeto para mantê-lo.
- Se algo não puder ser convertido com exatidão, uma janela lista os avisos, então nada se perde em silêncio.
- Se ele encontrar a pasta do seu projeto Unity, as imagens do design são localizadas automaticamente.

## Não perca seu trabalho

- Salvamento automático: mais ou menos a cada minuto o Lienzo UI salva uma cópia de recuperação. Você pode desativar em Acessibilidade › Salvamento automático.
- Se o aplicativo fechar de forma inesperada, na próxima vez ele pergunta “Recuperar o trabalho não salvo…?”. Clique em Restaurar para recuperá-lo ou em Descartar para ignorá-lo. O trabalho recuperado ainda não é um arquivo salvo: pressione Ctrl+S para mantê-lo.
- Ctrl+S continua salvando o seu projeto como sempre.
- Desfazer (Ctrl+Z) lembra até 200 passos (e tem um limite de memória). Se os mais antigos forem descartados, a barra de status mostra “Histórico reduzido”.

## Comunidade

A aba Comunidade na barra à esquerda é um catálogo compartilhado de plugins, imagens, fontes, modelos, elementos e temas:

- Explorar e instalar não exige conta: pesquise e clique em Instalar.
- Para enviar, denunciar ou dar corações, você entra com GitHub ou Google e escolhe um nome público. Sem senhas: o app guarda apenas esse nome.
- Ao criar seu perfil você aceita as regras: nada de malware, ódio, plágio nem conteúdo +18 sem marcação. O texto completo está em docs/TERMS.md e docs/COMMUNITY_GUIDELINES.md.
- O conteúdo +18 fica oculto, a menos que você entre na conta e ative “Mostrar conteúdo +18”.
- Tudo o que é compartilhado é revisado antes de ser publicado, e você pode denunciar o que violar as regras.

Em fontes e plugins, pressione Prévia para ver um texto de exemplo, ou para ler o que um plugin faz e o seu código, antes de instalar; nada é instalado. Pressione Traduzir para ler qualquer descrição no seu idioma. Ele usa um serviço online gratuito, só quando você pressiona, e «Ver original» volta ao texto original.

## Próximos passos

- [Tutorial para profissionais](TUTORIAL_PROS.pt.md): o que a exportação gera e onde colocar sua lógica.
- [Servidor MCP](MCP.md): peça alterações a uma IA em linguagem natural.

<!-- lienzo-ui:whats-new -->

## Exportar para Roblox e Fortnite

Pressione Exportar (Ctrl+E) e escolha a pasta do projeto: o motor é detectado.

- Roblox (um projeto Rojo ou uma pasta com um arquivo de place): você recebe um .rbxmx ScreenGui para inserir em StarterGui, seu próprio script View e as imagens. Envie as imagens e escreva seus IDs em images.luau. O layout vertical é aplicado em telas altas.
- Para traduções, marque “Ajustar o texto à sua caixa (Roblox)” nas configurações da tela: textos mais longos diminuem para caber.
- Fortnite (UEFN), experimental: código Verse UI que ainda não foi compilado no UEFN.

Guias: docs/ROBLOX.md e docs/FORTNITE.md.

## RPG Maker MV, Visual Novel Maker, RPG in a Box

- RPG Maker MV: ative o plugin LienzoUI no Plugin Manager e use o comando de plugin “LienzoUI open Name” (menu) ou “LienzoUI hud Name”. O arquivo de eventos conecta controles a switches, variáveis e eventos comuns.
- Visual Novel Maker: feche o projeto antes de exportar; depois edite qualquer script e salve para que o editor reconstrua o jogo. Exiba-o a partir de um comando Script com LienzoUI.open("Name").
- RPG in a Box: o design vira um widget; exiba-o com show_widget("name"). Os botões usam o tema do seu jogo.

Mantenha uma cópia do seu projeto. Guias: docs/RPGMAKER.md, docs/VNMAKER.md e docs/RPGINABOX.md.

## Photopea, PhotoCraft e ForgeGUI

- Saída em PSD: “Imagem…” e escolha PSD. Cada elemento é uma camada e a hierarquia vira grupos; os textos são salvos como pixels.
- Entrada de PSD: Arquivo › Importar PSD…. Cada camada vira um elemento de imagem, mantendo os grupos.
- Pacotes de arte: em Imagens, “Importar pacote (ZIP)…” ou “Importar pasta…” trazem tudo o que uma exportação do ForgeGUI (ou qualquer pacote de ícones) contém.

Guias: docs/PSD_AND_TOOLS.md e docs/FORGEGUI.md.

## Ferramentas de edição

- Copiar estilo / colar estilo: Ctrl+Alt+C e Ctrl+Alt+V.
- Conta-gotas: pressione I e clique em uma cor; com Shift, ela vai para a borda.
- Histórico: Ctrl+H lista seus passos; clique em um para ir até ele.
- Ajustar imagem…: brilho, contraste, saturação, matiz, inverter, girar e aparar. Sua imagem original continua na biblioteca.
- Imagem… (Ctrl+Alt+E): salve o design como PNG, JPEG, WebP, BMP, PDF ou PSD.

## Trabalhar com assistentes de IA

O Lienzo UI inclui um servidor MCP (a pasta mcp) para Claude, Cursor, VS Code e outros assistentes. Eles podem criar designs a partir de modelos, editar elementos, revisá-los, tirar capturas de tela e exportar para qualquer motor.

- Ferramentas extras importam pacotes de imagens e arquivos PSD, salvam arquivos PSD e gravam IDs de imagens do Roblox.
- As exportações gravam direto no projeto: peça uma simulação (dry run) primeiro e leia a lista.

Guia: docs/MCP.md.

## Seu assistente de IA, dentro do Lienzo UI

O Lienzo UI inclui um servidor MCP: um pequeno programa que permite que um assistente como Claude, Cursor, VS Code ou Windsurf trabalhe nos seus designs com você.

Ele pode criar designs a partir de modelos, alterar elementos, revisá-los, tirar capturas de tela e exportar para qualquer motor.

Você só precisa do Node.js 18 ou superior. As próximas páginas fazem a conexão passo a passo; cada uma tem um botão para copiar o que você precisa.

## Passo 1: conectar o Claude Code

Abra um terminal, cole o comando abaixo e pressione Enter. Ele registra o servidor com o nome “lienzo-ui”.

Depois, inicie o Claude Code e digite /mcp para conferir se está conectado.

```powershell
claude mcp add lienzo-ui -- node "PATH/TO/lienzo-ui/mcp/lienzo-ui-mcp.mjs"
```

## Passo 2: ou conectar outro app

Claude Desktop, Cursor e Windsurf usam um arquivo de configuração JSON (claude_desktop_config.json, .cursor/mcp.json…). Adicione o bloco abaixo, salve e reinicie o app.

O VS Code usa .vscode/mcp.json com “servers” em vez de “mcpServers” e "type": "stdio".

```json
{ "mcpServers": { "lienzo-ui": { "command": "node", "args": ["PATH/TO/lienzo-ui/mcp/lienzo-ui-mcp.mjs"] } } }
```

## Passo 3: seu primeiro design

Copie este pedido e cole no chat do seu assistente:

> Chame lienzo_info, depois crie um design chamado Loja a partir de um modelo, com um título, três cartões de itens e um botão Comprar. Mostre-me uma captura de tela.

Os designs são salvos na pasta designs do servidor; abra-os no Lienzo UI em Arquivo › Abrir.

## Passo 4: refinar e revisar

Peça alterações com as suas próprias palavras. Por exemplo:

> Deixe o botão Comprar maior e verde, depois execute review_design em Loja e corrija todos os problemas que ele apontar.

A revisão verifica texto pequeno, pouco contraste, alvos de toque pequenos, elementos fora da página e imagens ausentes.

## Passo 5: exportar com segurança

A exportação grava direto no projeto do seu jogo: a única confirmação é a que o seu assistente pede. Comece sempre com uma simulação (dry run):

> Exporte Loja para o meu projeto em C:\Jogos\MeuJogo com dry_run true, mostre-me a lista de arquivos e aguarde o meu OK antes de exportar.

Use controle de versão no seu projeto para que qualquer exportação possa ser desfeita.

## Passo 6: arte, PSD e Roblox

O servidor também importa arte e arquivos:

> Importe as imagens de C:\Downloads\icons.zip e use o ícone de moeda em Loja.

> Crie um design a partir de C:\Arte\menu.psd.

> Salve Loja como PSD.

> Grave estes IDs de assets do Roblox no design Loja exportado e exporte novamente.

Todas as ferramentas e seus parâmetros estão em docs/MCP.md.
