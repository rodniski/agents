# Antes e depois

Os "antes" passam numa caça de palavras e mesmo assim soam a IA: o defeito é de estrutura. Os fatos dos "depois" vieram de
quem conhecia o caso. Sem o fato, pergunte ou deixe a lacuna à vista.

## Resposta no chat

> Investiguei os timeouts do login. Primeiro olhei os logs, depois o balanceador e por fim o pool de conexões. No fim das
> contas, o problema era o tamanho do pool. Isso mostra como pequenos detalhes de configuração impactam a confiabilidade.

> O login dá timeout porque o pool do banco para em 10 conexões (`config/db.go:42`). Subi pra 50 e o p99 caiu de 8,1 s
> pra 240 ms. Não verifiquei se o cache esconde o mesmo limite com tráfego real.

A conclusão abre, o arquivo e os números entram, a moral sai e a pendência aparece.

## PR (inglês)

> ## Summary
> This PR improves the reliability of the notification system.
> ## Changes
> - Refactored the retry logic
> - Updated the queue configuration
> ## Impact
> These changes make notifications more robust and ensure a better experience for users.

> Push notifications were dropped whenever APNs returned 429, because the retry ran once with no backoff. Retries now back
> off exponentially (max 5, `retry.go`), and the queue keeps failed jobs for 24 h instead of discarding them.
>
> Tested against a mocked 429 storm. Not tested on Android/FCM, which uses a different path.

Os três títulos só existiam por simetria. Se o repo tem template de PR, siga o template e aplique isso dentro dele.

## E-mail

> Espero que esteja bem. Gostaria de entrar em contato sobre o cronograma do projeto. Após cuidadosa consideração de
> diversos fatores, acreditamos que pode ser benéfico ajustar a data de entrega. Agradecemos a compreensão.

> Não vamos entregar no dia 14/11. O sandbox do provedor de pagamento ficou nove dias fora do ar, e sem ele não dá pra
> certificar. A nova previsão é 28/11. Confirmo na sexta, quando o suporte deles responder.

## Documentação (inglês)

> Authentication is a crucial part of any modern application. In this guide, we will walk through the process step by step.
> By the end, you will have a solid understanding of how authentication works.

> To add login, install `auth-kit`, set `AUTH_ISSUER` and `AUTH_CLIENT_ID`, and call `requireUser()` in any loader that
> needs a session. The rest of this page covers the provider settings and what to do when the callback fails.

## Passo a passo com aviso

> Para rotacionar a chave, a antiga deve ser revogada após a nova ter sido gerada e implantada, o que é importante pois
> pode haver indisponibilidade. Obs.: reinicie também os workers.

> Faça entre 2h e 5h, quando o tráfego é menor.
>
> 1. Gere a chave nova no Infisical.
> 2. Faça o deploy dela na API e nos workers.
> 3. Reinicie os workers. Eles só leem a chave ao subir.
> 4. Revogue a chave antiga.
>
> Não revogue a chave antiga antes do passo 3: as requisições assinadas com ela falham até os workers reiniciarem.

O reinício saiu da observação e virou passo.

## Correção exagerada

> Então. Login quebrou. Pool minúsculo, sinceramente. Aumentei. Mais rápido agora, acho? Vai saber.

Frase picotada, gíria encenada e dúvida inventada. O alvo é a resposta do primeiro exemplo.
