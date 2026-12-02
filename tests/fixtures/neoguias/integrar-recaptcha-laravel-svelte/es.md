---
title: "Cómo integrar reCAPTCHA en Laravel con Svelte"
slug: integrar-recaptcha-laravel-svelte
description: "Integra Google reCAPTCHA en Laravel con Svelte usando Laracaptcha: formulario, validación del token, errores y pruebas."
date: 2026-12-18
category: svelte
tags: [laravel]
author: neeonez
draft: false
---

En este tutorial vamos a ver cómo añadir **reCAPTCHA a Laravel con Svelte**. Montaremos un formulario con Svelte 5, enlazaremos su estado con el widget de Google y mostraremos las respuestas de Laravel en la misma pantalla.

Comenzaremos con reCAPTCHA v2 y su casilla de verificación. Después veremos cómo configurar v3 y solicitar una respuesta reciente justo antes de enviar el formulario.

## Introducción

Para seguir los pasos conviene conocer estas herramientas:

- **PHP**: [Tutorial de PHP](/php/).
- **HTML**: [Tutorial de HTML](/html/).
- **Svelte**: [Guía para trabajar con Svelte](/login-sin-contrasena-laravel-svelte/).
- **Node.js**: [Cómo instalar Node.js](/instalar-node-ubuntu/).
- **Consola**: [Introducción a la línea de comandos](/linea-de-comandos/).

Necesitarás PHP 8.3 o posterior y [Composer](https://getcomposer.org/). Para compilar la interfaz utilizaremos Node.js 24 y npm. El formulario terminado tendrá este aspecto:

![Formulario de contacto con Laravel, Svelte y reCAPTCHA](/images/posts/integrar-recaptcha-laravel-svelte/formulario.webp)

## Instala las dependencias

Para resolver la integración utilizaremos [Laracaptcha](https://github.com/edulazaro/laracaptcha), que incluye tanto el componente Svelte como la regla del servidor. Su configuración pública viajará desde Laravel y la clave secreta se quedará en PHP.

En este ejemplo trabajaremos con Laravel 13, Svelte 5 y Vite. Desde un directorio nuevo puedes preparar el proyecto así:

```bash
composer create-project laravel/laravel:^13.0 contacto-recaptcha-svelte
cd contacto-recaptcha-svelte
composer require edulazaro/laracaptcha:^1.2
npm install svelte@^5.57
npm install -D @sveltejs/vite-plugin-svelte@^7.3
```

## Configura reCAPTCHA

El primer paso será configurar el proveedor `recaptcha_v2`. Para seguir la guía en local utilizaremos las [claves de Google destinadas a pruebas](https://developers.google.com/recaptcha/docs/faq), que muestran una advertencia en la propia casilla. Añade estas variables a `.env`:

```dotenv
CAPTCHA_DRIVER=recaptcha_v2
RECAPTCHA_KEY=6LeIxAcTAAAAAJcZVRqyHh71UMIEGNQ_MXjiZKhI
RECAPTCHA_SECRET=6LeIxAcTAAAAAGG-vFI1TnRWxMZNFuojJ4WifJWe

CACHE_STORE=file
SESSION_DRIVER=file
MAIL_MAILER=log
MAIL_FROM_ADDRESS=web@example.com
MAIL_FROM_NAME="Mi aplicación"
CONTACT_RECIPIENT=contacto@example.com
```

El archivo de sesión y la caché nos permiten probar este formulario sin preparar una base de datos. Si vienes de otra configuración, ejecuta `php artisan config:clear` después de modificar las variables.

## Prepara el correo de contacto

Cuando la verificación termine correctamente, Laravel enviará el contenido a un destinatario fijo. Vamos a preparar ese correo mediante un Mailable y una plantilla de texto. Dejaremos el transporte en modo `log` para que puedas ver el resultado sin realizar envíos externos.

Ejecuta este comando para añadir el correo a la aplicación:

```bash
php artisan make:mail ContactMessage --view=mail.contact
```

Prepararemos `app/Mail/ContactMessage.php` con dos métodos: uno para los datos del sobre y otro para seleccionar la plantilla del mensaje:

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

Escribe en `resources/views/mail/contact.blade.php` los campos que queremos incluir en el mensaje de contacto:

```blade
Nombre: {{ $senderName }}
Email: {{ $senderEmail }}

{{ $messageBody }}
```

Por último, necesitamos `config/contact.php` para leer la dirección a la que llegarán las consultas:

```php
<?php

return ['recipient' => env('CONTACT_RECIPIENT', 'contacto@example.com')];
```

Cuando respondas al correo se utilizará la dirección del formulario. El envío original continuará saliendo desde la cuenta definida para tu web.

## Valida el formulario en Laravel

La interfaz enviará un objeto JSON con los datos y el token. Laravel comprobará los campos y consultará a Google a través de la regla de Laracaptcha. Si el formulario se acepta devolveremos un mensaje que Svelte podrá presentar al visitante:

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
        return view('contact', ['captcha' => Captcha::props(action: 'contact')]);
    }

    public function store(Request $request): JsonResponse
    {
        $data = $request->validate([
            'name' => ['required', 'string', 'max:100'],
            'email' => ['required', 'email', 'max:254'],
            'message' => ['required', 'string', 'min:10', 'max:3000'],
            'captcha' => ['required', CaptchaRule::make(action: 'contact')],
        ]);

        Mail::to(config('contact.recipient'))->send(new ContactMessage(
            $data['name'], $data['email'], $data['message'],
        ));

        return response()->json(['message' => 'Hemos recibido tu mensaje.']);
    }
}
```

## Define las rutas

La página inicial responderá a GET y el formulario utilizará POST sobre `/contacto`. Registra ambas rutas con nombre en `routes/web.php`, dejando el límite de intentos en la que procesa los mensajes:

```php
<?php

use App\Http\Controllers\ContactController;
use Illuminate\Support\Facades\Route;

Route::get('/contacto', [ContactController::class, 'create'])->name('contact.create');
Route::post('/contacto', [ContactController::class, 'store'])
    ->middleware('throttle:5,1')->name('contact.send');
```

## Configura Vite para Svelte

Vamos a preparar `vite.config.js` con el plugin que procesa Svelte y la dirección del componente que instalamos mediante Composer:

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

La ruta `@laracaptcha` conduce al JavaScript del paquete PHP. Su componente Svelte se compilará junto al que vamos a crear para el formulario.

## Monta el formulario en la vista

Svelte arrancará desde `resources/views/contact.blade.php`. Allí dejamos las opciones públicas del captcha y la cabecera CSRF que luego leerá el formulario:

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

El archivo `resources/js/app.js` arrancará el componente de Svelte con las props recibidas:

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

Prepararemos el componente `resources/js/ContactForm.svelte` con las runas de Svelte 5. Las props contendrán la configuración pública y el endpoint; el estado local guardará los campos, los errores y la confirmación de Laravel:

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
    <p class="eyebrow">reCAPTCHA · Laravel + Svelte</p>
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

El enlace `bind:token={form.captcha}` mantiene actualizada la respuesta de Google. Por otro lado, `bind:this={captchaWidget}` nos permite ejecutar métodos del widget sin buscarlo manualmente en el DOM.

Una petición rechazada conserva el texto introducido y muestra los errores junto al campo correspondiente. Al terminar se solicita un captcha nuevo, incluso después del éxito. El botón impide los envíos mientras falta el token, aunque la validación definitiva continúa en el servidor.

## Añade los estilos

La hoja `public/contacto.css` dará estilo a la tarjeta y a los avisos. Puedes utilizar este contenido como punto de partida antes de adaptar la apariencia a tu aplicación:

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

Compila el componente y visita `/contacto` con el servidor de Laravel activo. Marca la casilla, envía un mensaje y revisa la confirmación. El correo de desarrollo quedará en `storage/logs/laravel.log`; prueba también con un dato inválido para revisar la presentación de errores.

Para compilar Svelte y arrancar la aplicación:

```bash
npm run build
php artisan serve
```

El mensaje completo se puede leer en el archivo de registro:

```bash
tail -f storage/logs/laravel.log
```

## Adapta la integración a reCAPTCHA v3

Para utilizar v3 crea primero sus credenciales. Las claves de v2 que usamos al comenzar no son válidas para evaluar sus puntuaciones. Sustituye la configuración por este bloque:

```dotenv
CAPTCHA_DRIVER=recaptcha_v3
RECAPTCHA_V3_KEY=tu_clave_publica_v3
RECAPTCHA_V3_SECRET=tu_clave_secreta_v3
RECAPTCHA_V3_MIN_SCORE=0.5
```

En Svelte debemos pedir una respuesta reciente al comenzar el bloque `try`, antes de llamar a `fetch`:

```js
form.captcha = await captchaWidget.execute();
if (!form.captcha) {
    throw new Error('No se pudo obtener el token.');
}
```


Revisa el umbral `0.5` con tráfico de tu web antes de endurecerlo. La [guía oficial de v3](https://developers.google.com/recaptcha/docs/v3) explica cómo valorar la puntuación. Laravel conservará también la comprobación de la acción `contact`.

## Revisa la configuración del servidor

Antes de abrir el formulario al público, prepara el correo y las claves de tu web. El backend puede rechazar respuestas de otros hostnames con la siguiente configuración:

```dotenv
CAPTCHA_HOSTNAMES=ejemplo.com,www.ejemplo.com
```

Indica tus hostnames de producción cuando utilices las claves reales. En reCAPTCHA, el token [solo sirve para una verificación y caduca en dos minutos](https://developers.google.com/recaptcha/docs/verify). Ese control debe continuar en Laravel, con la clave privada fuera del navegador.

Cuando abandones el modo `log`, ajusta `MAIL_MAILER` y las credenciales de envío. Una cola puede procesar el correo después, pero el formulario debe validar el captcha antes de crear el trabajo.

## Comprueba la validación con tests

En la suite de Laravel vamos a sustituir la comprobación externa por `Captcha::fake()`. El método acepta el token de prueba y permite centrarse en el formulario; si necesitas un fallo, utiliza `Captcha::fake(false)` en otro caso.

Podemos incorporar el caso a un test nuevo de Laravel:

```bash
php artisan make:test ContactFormTest --phpunit
```

Usaremos estas importaciones y un método de prueba dentro de la clase que acaba de generar Artisan:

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

Para ejecutar el caso utiliza `php artisan test --filter=ContactFormTest`. Es importante revisar también que no se envíen correos con tokens ausentes, fallidos o consumidos.

## Finalizando

Con esto tendrás reCAPTCHA integrado en Svelte y Laravel sin recargar la página al enviar. Puedes extender el formulario manteniendo las mismas props del widget y la validación en el backend. Si optas por v3, utiliza claves de ese tipo y ajusta la puntuación con los resultados de tu propio sitio.

- ::: if-published post="integrar-turnstile-laravel-svelte"
  **Turnstile con Svelte**: [Cómo integrar Turnstile en Laravel con Svelte](/integrar-turnstile-laravel-svelte/).
  :::

- ::: if-published post="integrar-recaptcha-laravel"
  **reCAPTCHA con Blade**: [Cómo integrar reCAPTCHA en Laravel](/integrar-recaptcha-laravel/).
  :::

- ::: if-published post="integrar-recaptcha-laravel-livewire"
  **reCAPTCHA con Livewire**: [Cómo integrar reCAPTCHA en Laravel con Livewire](/integrar-recaptcha-laravel-livewire/).
  :::

- ::: if-published post="integrar-recaptcha-laravel-vue"
  **reCAPTCHA con Vue**: [Cómo integrar reCAPTCHA en Laravel con Vue](/integrar-recaptcha-laravel-vue/).
  :::

- ::: if-published post="integrar-recaptcha-laravel-react"
  **reCAPTCHA con React**: [Cómo integrar reCAPTCHA en Laravel con React](/integrar-recaptcha-laravel-react/).
  :::

Esto ha sido todo. ¡Espero que te resulte útil!
