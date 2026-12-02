---
title: "Cómo integrar Turnstile en Laravel con Svelte"
slug: integrar-turnstile-laravel-svelte
description: "Integra Cloudflare Turnstile en Laravel con Svelte usando Laracaptcha: formulario, validación del token, errores y pruebas."
date: 2026-12-13
category: svelte
tags: [laravel]
author: neeonez
draft: false
---

En este tutorial vamos a ver cómo integrar **Turnstile en Laravel con Svelte**. Vamos a crear un formulario de contacto con Svelte 5, enviar sus datos como JSON y dejar que Laravel verifique el captcha antes de procesar la consulta.

El componente estará montado en una vista Blade mediante Vite. Utilizaremos el estado reactivo de Svelte y el componente que incluye Laracaptcha para mantener el token sincronizado con el formulario.

## Introducción

Antes de continuar, te vendrá bien tener a mano estas guías:

- **PHP**: [Tutorial de PHP](/php/).
- **HTML**: [Tutorial de HTML](/html/).
- **Svelte**: [Guía para trabajar con Svelte](/login-sin-contrasena-laravel-svelte/).
- **Node.js**: [Cómo instalar Node.js](/instalar-node-ubuntu/).
- **Consola**: [Introducción a la línea de comandos](/linea-de-comandos/).

Necesitarás PHP 8.3 o posterior y [Composer](https://getcomposer.org/). Para compilar la interfaz utilizaremos Node.js 24 y npm. El formulario terminado tendrá este aspecto:

![Formulario de contacto con Laravel, Svelte y Turnstile](/images/posts/integrar-turnstile-laravel-svelte/formulario.webp)

## Instala las dependencias

[Laracaptcha](https://github.com/edulazaro/laracaptcha) incorpora desde la versión 1.2 un componente para Svelte 5. Ofrece una propiedad enlazable para el token y métodos para pedir una comprobación nueva; en Laravel tendremos la regla que verifica la respuesta.

Podemos preparar una aplicación de Laravel 13 con Svelte y su plugin de Vite utilizando los siguientes comandos:

```bash
composer create-project laravel/laravel:^13.0 contacto-turnstile-svelte
cd contacto-turnstile-svelte
composer require edulazaro/laracaptcha:^1.2
npm install svelte@^5.57
npm install -D @sveltejs/vite-plugin-svelte@^7.3
```

## Configura Turnstile

La configuración inicial utilizará las [claves de prueba que proporciona Cloudflare](https://developers.cloudflare.com/turnstile/troubleshooting/testing/). Nos servirán para probar el widget en local. Guárdalas en `.env` junto con la selección de Turnstile como proveedor del captcha:

```dotenv
CAPTCHA_DRIVER=turnstile
TURNSTILE_KEY=1x00000000000000000000AA
TURNSTILE_SECRET=1x0000000000000000000000000000000AA

CACHE_STORE=file
SESSION_DRIVER=file
MAIL_MAILER=log
MAIL_FROM_ADDRESS=web@example.com
MAIL_FROM_NAME="Mi aplicación"
CONTACT_RECIPIENT=contacto@example.com
```

Usaremos archivos para la sesión y la caché, de manera que este ejemplo no necesita tablas propias. Si tenías la configuración cacheada, actualízala con `php artisan config:clear`.

## Prepara el correo de contacto

Para completar el ejemplo, enviaremos un correo cuando la consulta sea válida. Su contenido irá en una vista de texto y el destinatario se configurará desde el servidor. Durante el desarrollo, el transporte de correo escribirá el mensaje en el registro para poder revisarlo.

Comienza generando los dos archivos que necesita el mensaje:

```bash
php artisan make:mail ContactMessage --view=mail.contact
```

En `app/Mail/ContactMessage.php` vamos a declarar los datos que necesita la plantilla. El Mailable se encargará también de colocar la dirección de respuesta:

```php
<?php

namespace App\Mail;

use Illuminate\Mail\Mailable;
use Illuminate\Mail\Mailables\Address;
use Illuminate\Mail\Mailables\Content;
use Illuminate\Mail\Mailables\Envelope;

class ContactMessage extends Mailable
{
    public function __construct(
        public string $senderName,
        public string $senderEmail,
        public string $messageBody,
    ) {}

    public function envelope(): Envelope
    {
        return new Envelope(
            subject: 'Consulta desde la web',
            replyTo: [new Address($this->senderEmail, $this->senderName)],
        );
    }

    public function content(): Content
    {
        return new Content(text: 'mail.contact');
    }
}
```

El archivo `resources/views/mail/contact.blade.php` puede quedar así para presentar la consulta sin formato adicional:

```blade
Nombre: {{ $senderName }}
Email: {{ $senderEmail }}

{{ $messageBody }}
```

La dirección que recibirá los mensajes se resolverá en `config/contact.php` utilizando esta variable de entorno:

```php
<?php

return ['recipient' => env('CONTACT_RECIPIENT', 'contacto@example.com')];
```

El Mailable conserva el email de contacto en `replyTo`, mientras la identidad de envío sigue dependiendo de la configuración del servidor.

## Valida el formulario en Laravel

Svelte necesitará conocer las opciones públicas del widget y la URL a la que enviará la consulta. El controlador preparará la primera parte y validará el POST cuando llegue. Una vez generado `ContactController`, coloca esta lógica en su interior:

```bash
php artisan make:controller ContactController
```

```php
<?php

namespace App\Http\Controllers;

use App\Mail\ContactMessage;
use EduLazaro\Laracaptcha\Facades\Captcha;
use EduLazaro\Laracaptcha\Rules\Captcha as CaptchaRule;
use Illuminate\Http\JsonResponse;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Mail;
use Illuminate\View\View;

class ContactController extends Controller
{
    public function create(): View
    {
        return view('contact', ['captcha' => Captcha::props()]);
    }

    public function store(Request $request): JsonResponse
    {
        $data = $request->validate([
            'name' => ['required', 'string', 'max:100'],
            'email' => ['required', 'email', 'max:254'],
            'message' => ['required', 'string', 'min:10', 'max:3000'],
            'captcha' => ['required', new CaptchaRule],
        ]);

        Mail::to(config('contact.recipient'))->send(new ContactMessage(
            $data['name'], $data['email'], $data['message'],
        ));

        return response()->json(['message' => 'Hemos recibido tu mensaje.']);
    }
}
```

## Define las rutas

Vamos a definir la página y el envío en las rutas web de Laravel. El componente recibirá la dirección del POST desde Blade, por lo que no tendremos que escribirla de nuevo en JavaScript. Añade a `routes/web.php`:

```php
<?php

use App\Http\Controllers\ContactController;
use Illuminate\Support\Facades\Route;

Route::get('/contacto', [ContactController::class, 'create'])->name('contact.create');
Route::post('/contacto', [ContactController::class, 'store'])
    ->middleware('throttle:5,1')->name('contact.send');
```

## Configura Vite para Svelte

El plugin de Svelte compilará nuestro componente y el alias permitirá cargar el widget. Prepara `vite.config.js` con estas opciones:

```js
import { defineConfig } from 'vite';
import laravel from 'laravel-vite-plugin';
import { svelte } from '@sveltejs/vite-plugin-svelte';

export default defineConfig({
    plugins: [
        laravel({ input: ['resources/js/app.js'], refresh: true }),
        svelte(),
    ],
    resolve: {
        alias: {
            '@laracaptcha': new URL('./vendor/edulazaro/laracaptcha/resources/js', import.meta.url).pathname,
        },
    },
});
```

Este alias permite importar el componente incluido en `vendor`. No necesitamos una instalación independiente del widget en npm.

## Monta el formulario en la vista

La vista `resources/views/contact.blade.php` tendrá el elemento donde se monta Svelte, la configuración pública y el token necesario para enviar el POST:

```blade
<!doctype html>
<html lang="es">
<head>
    <meta charset="utf-8">
    <meta name="viewport" content="width=device-width, initial-scale=1">
    <title>Formulario de contacto</title>
    <link rel="stylesheet" href="{{ asset('contacto.css') }}">
    <meta name="csrf-token" content="{{ csrf_token() }}">
    @vite('resources/js/app.js')
</head>
<body>
<div id="contact-app"
    data-captcha="{{ json_encode($captcha) }}"
    data-endpoint="{{ route('contact.send') }}"></div>
</body>
</html>
```

Desde `resources/js/app.js` montaremos Svelte y le entregaremos los atributos como props:

```js
import { mount } from 'svelte';
import ContactForm from './ContactForm.svelte';

const element = document.getElementById('contact-app');

mount(ContactForm, {
    target: element,
    props: {
        captcha: JSON.parse(element.dataset.captcha),
        endpoint: element.dataset.endpoint,
    },
});
```

## Construye el formulario con Svelte

Crea `resources/js/ContactForm.svelte` y prepara el formulario con `$state`. La directiva `bind:token` conectará Turnstile con `form.captcha`, mientras que `bind:this` nos permitirá reiniciar el widget al terminar la petición:

```svelte
<script>
    import { Captcha } from '@laracaptcha/svelte';

    let { captcha, endpoint } = $props();
    let form = $state({ name: '', email: '', message: '', captcha: '' });
    let errors = $state({});
    let notice = $state('');
    let busy = $state(false);
    let captchaWidget;

    async function submit(event) {
        event.preventDefault();
        busy = true;
        errors = {};
        notice = '';

        try {
            const response = await fetch(endpoint, {
                method: 'POST',
                headers: {
                    Accept: 'application/json',
                    'Content-Type': 'application/json',
                    'X-CSRF-TOKEN': document.querySelector('meta[name="csrf-token"]').content,
                },
                body: JSON.stringify(form),
            });
            const result = await response.json();

            if (!response.ok) {
                errors = result.errors ?? { form: ['No se pudo enviar. Espera unos segundos y repite la operación.'] };
                return;
            }

            notice = result.message;
            form.name = '';
            form.email = '';
            form.message = '';
        } catch {
            errors = { form: ['No se pudo completar la petición. Comprueba tu conexión antes de volver a intentarlo.'] };
        } finally {
            busy = false;
            captchaWidget?.reset();
            form.captcha = '';
        }
    }
</script>

<main>
    <p class="eyebrow">Turnstile · Laravel + Svelte</p>
    <h1>Escríbenos</h1>
    <p>Envíanos tu consulta desde este formulario.</p>
    {#if notice}<p class="success" role="status">{notice}</p>{/if}
    {#if errors.form}<p class="error" role="alert">{errors.form[0]}</p>{/if}

    <form onsubmit={submit}>
        <label for="name">Nombre</label>
        <input id="name" bind:value={form.name} required maxlength="100" autocomplete="name">
        {#if errors.name}<p class="error">{errors.name[0]}</p>{/if}

        <label for="email">Email</label>
        <input id="email" type="email" bind:value={form.email} required maxlength="254" autocomplete="email">
        {#if errors.email}<p class="error">{errors.email[0]}</p>{/if}

        <label for="message">Mensaje</label>
        <textarea id="message" bind:value={form.message} required minlength="10" maxlength="3000"></textarea>
        {#if errors.message}<p class="error">{errors.message[0]}</p>{/if}

        <div class="captcha">
            <Captcha {...captcha} bind:token={form.captcha} bind:this={captchaWidget} language="es"
                onError={() => errors = { captcha: ['La comprobación no se ha cargado. Recarga la página.'] }} />
            {#if errors.captcha}<p class="error">{errors.captcha[0]}</p>{/if}
        </div>
        <button disabled={busy || !form.captcha}>{busy ? 'Enviando…' : 'Enviar mensaje'}</button>
    </form>
</main>
```

Los campos utilizan `bind:value`, de modo que el objeto reactivo contiene los valores que enviaremos. Con `onsubmit` interceptamos el envío normal y utilizamos `fetch` para recibir los errores del servidor sin abandonar el componente.

La respuesta del captcha se borra en `finally`, junto con el reinicio del widget. Si la consulta se acepta, también vaciamos nombre, email y mensaje. Cuando falla la validación conservamos esos campos para que el usuario pueda corregirlos.

## Añade los estilos

Vamos a cargar el CSS desde un archivo público para que la vista y el componente compartan su presentación. En `public/contacto.css` puedes guardar estas reglas y ajustarlas después a los colores de tu web:

```css
* { box-sizing: border-box; }
body { margin: 0; background: #f2f5f9; color: #172033; font: 16px/1.5 system-ui, sans-serif; }
main { width: min(560px, calc(100% - 32px)); margin: 40px auto; padding: 24px; background: white; border: 1px solid #dce3ed; border-radius: 16px; }
h1 { margin: 4px 0 12px; font-size: 28px; }
.eyebrow { color: #4255b5; font-weight: 700; font-size: 14px; }
label { display: block; margin: 16px 0 5px; font-weight: 600; }
input, textarea { width: 100%; padding: 10px; border: 1px solid #aab6c7; border-radius: 6px; font: inherit; }
textarea { min-height: 100px; resize: vertical; }
.captcha { margin: 20px 0; }
button { width: 100%; padding: 12px; color: white; background: #344caa; border: 0; border-radius: 7px; font: inherit; cursor: pointer; }
button:disabled { opacity: .6; cursor: wait; }
.error { color: #a31521; }
.success { padding: 10px; background: #e5f5eb; color: #195e35; }
@media (max-width: 420px) { main { width: calc(100% - 16px); padding: 12px; margin: 16px auto; } }
```

## Prueba el formulario

Con los assets compilados y Laravel iniciado, abre `/contacto`. El widget de Turnstile debe aparecer antes del botón. Completa una consulta y comprueba que la confirmación llega a Svelte y que el correo está escrito en el log local.

Puedes construir el frontend y abrir el servidor así:

```bash
npm run build
php artisan serve
```

Abre el registro para revisar la consulta que se ha procesado:

```bash
tail -f storage/logs/laravel.log
```

## Prepara Turnstile para producción

Tras crear tu widget en Cloudflare, sustituye las credenciales de pruebas. Si añades una acción, por ejemplo `contact`, debes enviarla en las props de Svelte y comprobarla al validar la consulta en Laravel.

Laravel puede incluir la acción al construir las opciones públicas:

```php
Captcha::props(action: 'contact')
```

Completa el cambio verificando esa acción en el backend:

```php
CaptchaRule::make(action: 'contact')
```

Utiliza esta variante al introducir tus claves de producción. El token de las credenciales de prueba no permite exigir una acción definida para tu formulario.

## Revisa la configuración del servidor

Una vez terminado el ejemplo, sustituye el par de desarrollo y configura la cuenta de correo del servidor. Mediante esta variable puedes restringir los dominios aceptados:

```dotenv
CAPTCHA_HOSTNAMES=ejemplo.com,www.ejemplo.com
```

Este ajuste debe contener los dominios definitivos. Turnstile requiere [comprobar la respuesta desde el backend](https://developers.cloudflare.com/turnstile/get-started/server-side-validation/); su token caduca en cinco minutos y no es reutilizable. Evita introducir la clave secreta en el código de Svelte.

El modo `log` no entrega el mensaje. Para recibir consultas reales cambia `MAIL_MAILER` y sus credenciales. Si añades una cola de correo, autentica primero el token en esta petición.

## Comprueba la validación con tests

Para ensayar el envío desde PHP, Laracaptcha ofrece `Captcha::fake()` y su variante de rechazo `Captcha::fake(false)`. Permiten revisar las respuestas de Laravel sin depender del proveedor. Resérvalos para el entorno de tests.

Añade una prueba de servidor para el envío de la consulta:

```bash
php artisan make:test ContactFormTest --phpunit
```

Tras generar el test, incorpora estos imports fuera de la clase y el método de comprobación en su interior:

```php
use App\Mail\ContactMessage;
use EduLazaro\Laracaptcha\Facades\Captcha;
use Illuminate\Support\Facades\Mail;

public function test_contact_form_sends_a_verified_message(): void
{
    Captcha::fake();
    Mail::fake();

    $this->postJson('/contacto', [
        'name' => 'Edu',
        'email' => 'edu@example.com',
        'message' => 'Una consulta de prueba para el formulario.',
        'captcha' => 'test-token',
    ])->assertOk();

    Mail::assertSent(ContactMessage::class);
}
```

Puedes correr este caso con `php artisan test --filter=ContactFormTest`. Los siguientes tests deberían comprobar que no hay envío si falta el token, se rechaza o ya se utilizó.

## Finalizando

Ya tenemos un formulario de Svelte 5 protegido con Turnstile y validado por Laravel. El componente puede incorporarse a una página que ya utilice Blade o formar parte de una interfaz mayor. Si añades más acciones protegidas, valida un token nuevo antes de ejecutar cada una.

- ::: if-published post="integrar-turnstile-laravel"
  **Turnstile con Blade**: [Cómo integrar Turnstile en Laravel](/integrar-turnstile-laravel/).
  :::

- ::: if-published post="integrar-turnstile-laravel-livewire"
  **Turnstile con Livewire**: [Cómo integrar Turnstile en Laravel con Livewire](/integrar-turnstile-laravel-livewire/).
  :::

- ::: if-published post="integrar-turnstile-laravel-vue"
  **Turnstile con Vue**: [Cómo integrar Turnstile en Laravel con Vue](/integrar-turnstile-laravel-vue/).
  :::

- ::: if-published post="integrar-turnstile-laravel-react"
  **Turnstile con React**: [Cómo integrar Turnstile en Laravel con React](/integrar-turnstile-laravel-react/).
  :::

- ::: if-published post="integrar-recaptcha-laravel-svelte"
  **reCAPTCHA con Svelte**: [Cómo integrar reCAPTCHA en Laravel con Svelte](/integrar-recaptcha-laravel-svelte/).
  :::

Esto ha sido todo. ¡Espero que te resulte útil!
