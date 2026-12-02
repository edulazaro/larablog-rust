---
title: "Cómo integrar reCAPTCHA en Laravel con Vue"
slug: integrar-recaptcha-laravel-vue
description: "Integra Google reCAPTCHA en Laravel con Vue usando Laracaptcha: formulario, validación del token, errores y pruebas."
date: 2026-11-28
category: vue
tags: [laravel]
author: neeonez
draft: false
---

En este tutorial vamos a ver cómo proteger un formulario de **Laravel y Vue con Google reCAPTCHA**. Usaremos la casilla de reCAPTCHA v2 como punto de partida y dejaremos preparada la acción del formulario para una posible adaptación a v3.

Vue se encargará de mostrar los errores sin recargar la página. En Laravel comprobaremos tanto los campos como la respuesta de Google antes de procesar el mensaje.

## Introducción

Para seguir los pasos conviene conocer estas herramientas:

- **PHP**: [Tutorial de PHP](/php/).
- **HTML**: [Tutorial de HTML](/html/).
- **Vue**: [Guía para trabajar con Vue](/como-instalar-vue/).
- **Node.js**: [Cómo instalar Node.js](/instalar-node-ubuntu/).
- **Consola**: [Introducción a la línea de comandos](/linea-de-comandos/).

Necesitarás PHP 8.3 o posterior y [Composer](https://getcomposer.org/). Para compilar la interfaz utilizaremos Node.js 24 y npm. El formulario terminado tendrá este aspecto:

![Formulario de contacto con Laravel, Vue y reCAPTCHA](/images/posts/integrar-recaptcha-laravel-vue/formulario.webp)

## Instala las dependencias

Vamos a utilizar el componente Vue que incluye [Laracaptcha](https://github.com/edulazaro/laracaptcha) desde su versión 1.2. El paquete permite obtener las opciones públicas desde PHP y pasárselas al widget sin mantener dos configuraciones independientes.

El formulario se montará con Vue 3 y Vite en una página Blade de Laravel 13. Estos son los comandos para preparar las dependencias:

```bash
composer create-project laravel/laravel:^13.0 contacto-recaptcha-vue
cd contacto-recaptcha-vue
composer require edulazaro/laracaptcha:^1.2
npm install vue@^3.5
npm install -D @vitejs/plugin-vue@^6.0
```

## Configura reCAPTCHA

Para que el widget funcione durante el desarrollo podemos usar las [credenciales de prueba de reCAPTCHA v2](https://developers.google.com/recaptcha/docs/faq). Pégalas en `.env` junto al nombre del proveedor. La advertencia que muestra Google con estas claves es normal y no debe ocultarse:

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

Vamos a completar el recorrido de la consulta con un Mailable. El navegador enviará nombre, email y mensaje; el destinatario lo decidirá la configuración del servidor. Para revisar el resultado localmente utilizaremos el transporte de correo `log`.

Usa Artisan para crear el mensaje que enviará el controlador:

```bash
php artisan make:mail ContactMessage --view=mail.contact
```

Dejaremos la composición del mensaje en `app/Mail/ContactMessage.php`. Allí indicaremos la vista y los datos necesarios para generar el correo de la consulta:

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

Para poder revisar la consulta en el log, completa `resources/views/mail/contact.blade.php` con su nombre, email y texto:

```blade
Nombre: {{ $senderName }}
Email: {{ $senderEmail }}

{{ $messageBody }}
```

Crea también `config/contact.php`: desde ahí podremos cambiar el buzón sin modificar el controlador:

```php
<?php

return ['recipient' => env('CONTACT_RECIPIENT', 'contacto@example.com')];
```

El navegador no decide quién recibe la consulta. Solo proporciona los datos del visitante; el destino y el remitente quedan bajo el control de Laravel.

## Valida el formulario en Laravel

Desde Laravel debemos facilitar a Vue la clave pública y las opciones de reCAPTCHA. Al recibir el POST validaremos un campo llamado `captcha`, que contendrá el token generado en el navegador. La siguiente clase cubre ambas tareas:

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

Trabajaremos bajo `/contacto`, dentro de `routes/web.php`. El límite de peticiones afectará al POST y Laravel seguirá comprobando su token CSRF en cada envío. Añade las rutas así:

```php
<?php

use App\Http\Controllers\ContactController;
use Illuminate\Support\Facades\Route;

Route::get('/contacto', [ContactController::class, 'create'])->name('contact.create');
Route::post('/contacto', [ContactController::class, 'store'])
    ->middleware('throttle:5,1')->name('contact.send');
```

## Configura Vite para Vue

Configura `vite.config.js` para que el punto de entrada cargue Vue y pueda localizar los componentes del paquete:

```js
import { defineConfig } from 'vite';
import laravel from 'laravel-vite-plugin';
import vue from '@vitejs/plugin-vue';

export default defineConfig({
    plugins: [
        laravel({ input: ['resources/js/app.js'], refresh: true }),
        vue(),
    ],
    resolve: {
        alias: {
            '@laracaptcha': new URL('./vendor/edulazaro/laracaptcha/resources/js', import.meta.url).pathname,
        },
    },
});
```

El paquete de Composer ya contiene el componente Vue. La entrada `@laracaptcha` solo hace que Vite pueda resolverlo al compilar.

## Monta el formulario en la vista

En `resources/views/contact.blade.php` vamos a entregar a Vue los datos del widget y la dirección del envío. La página tendrá este contenido:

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

Prepara ahora `resources/js/app.js`: leeremos los atributos del elemento raíz para iniciar Vue:

```js
import { createApp } from 'vue';
import ContactForm from './ContactForm.vue';

const element = document.getElementById('contact-app');

createApp(ContactForm, {
    captcha: JSON.parse(element.dataset.captcha),
    endpoint: element.dataset.endpoint,
}).mount(element);
```

## Construye el formulario con Vue

Prepararemos los datos reactivos en `resources/js/ContactForm.vue`. El componente `Captcha` se enlaza con el estado del formulario y permite pedir un token nuevo mediante su referencia. También mostraremos por separado los errores de los campos y los de la petición:

```vue
<script setup>
import { reactive, ref } from 'vue';
import { Captcha } from '@laracaptcha/vue';

const props = defineProps({ captcha: Object, endpoint: String });
const form = reactive({ name: '', email: '', message: '', captcha: '' });
const errors = ref({});
const notice = ref('');
const busy = ref(false);
const captchaWidget = ref(null);

async function submit() {
    busy.value = true;
    errors.value = {};
    notice.value = '';

    try {
        const response = await fetch(props.endpoint, {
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
            errors.value = result.errors ?? { form: ['No se ha podido enviar. Espera un momento y prueba de nuevo.'] };
            return;
        }

        notice.value = result.message;
        Object.assign(form, { name: '', email: '', message: '' });
    } catch {
        errors.value = { form: ['No se pudo completar la petición. Comprueba tu conexión antes de volver a intentarlo.'] };
    } finally {
        busy.value = false;
        captchaWidget.value?.reset();
        form.captcha = '';
    }
}
</script>

<template>
    <main>
        <p class="eyebrow">reCAPTCHA · Laravel + Vue</p>
        <h1>Escríbenos</h1>
        <p>Envíanos tu consulta desde este formulario.</p>
        <p v-if="notice" class="success" role="status">{{ notice }}</p>
        <p v-if="errors.form" class="error" role="alert">{{ errors.form[0] }}</p>

        <form @submit.prevent="submit">
            <label for="name">Nombre</label>
            <input id="name" v-model="form.name" required maxlength="100" autocomplete="name">
            <p v-if="errors.name" class="error">{{ errors.name[0] }}</p>

            <label for="email">Email</label>
            <input id="email" v-model="form.email" type="email" required maxlength="254" autocomplete="email">
            <p v-if="errors.email" class="error">{{ errors.email[0] }}</p>

            <label for="message">Mensaje</label>
            <textarea id="message" v-model="form.message" required minlength="10" maxlength="3000"></textarea>
            <p v-if="errors.message" class="error">{{ errors.message[0] }}</p>

            <div class="captcha">
                <Captcha v-bind="captcha" v-model="form.captcha" ref="captchaWidget" language="es"
                    @error="errors = { captcha: ['No se pudo cargar la comprobación. Recarga la página.'] }" />
                <p v-if="errors.captcha" class="error">{{ errors.captcha[0] }}</p>
            </div>
            <button :disabled="busy || !form.captcha">{{ busy ? 'Enviando…' : 'Enviar mensaje' }}</button>
        </form>
    </main>
</template>
```

Los errores de validación llegan con estado HTTP 422 y Vue los representa junto a cada entrada. Para otras respuestas fallidas utilizaremos un aviso general, sin presentar al usuario el texto interno de una excepción.

La referencia `captchaWidget` permite reiniciar la casilla cuando termina la petición. Es importante obtener otro token incluso si el correo se envió correctamente, porque la siguiente consulta no puede reutilizar la respuesta anterior. La regla del controlador conserva además `action: 'contact'` para la variante v3.

## Añade los estilos

Podemos mejorar la presentación con una hoja de estilos pública. En `public/contacto.css` pondremos lo siguiente para que las etiquetas, el widget y los avisos mantengan un espaciado legible:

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

Después de compilar los archivos, visita `/contacto` y marca la casilla de pruebas. Una consulta válida recibirá la confirmación del servidor; si un campo falla, sus errores aparecerán sin salir de la página. El contenido del correo quedará en el registro de Laravel.

Primero compila Vue y después inicia el backend:

```bash
npm run build
php artisan serve
```

Revisa los correos registrados durante las pruebas:

```bash
tail -f storage/logs/laravel.log
```

## Adapta la integración a reCAPTCHA v3

La alternativa v3 requiere un registro con claves de ese tipo. No puedes comprobar sus puntuaciones con las credenciales públicas de v2. Actualiza el `.env` con estas opciones:

```dotenv
CAPTCHA_DRIVER=recaptcha_v3
RECAPTCHA_V3_KEY=tu_clave_publica_v3
RECAPTCHA_V3_SECRET=tu_clave_secreta_v3
RECAPTCHA_V3_MIN_SCORE=0.5
```

En el método de envío de Vue, solicita la respuesta dentro de `try` antes de ejecutar `fetch`:

```js
form.captcha = await captchaWidget.value.execute();
if (!form.captcha) {
    throw new Error('No se pudo obtener el token.');
}
```


Con `0.5` tienes un valor inicial que conviene evaluar con tu tráfico. Google explica cómo interpretarlo en su [documentación de acciones y puntuaciones](https://developers.google.com/recaptcha/docs/v3). La validación de Laravel esperará la acción `contact`.

## Revisa la configuración del servidor

Para desplegar la interfaz, utiliza las claves registradas para tu dominio y configura el correo de Laravel. Esta variable añade la comprobación del hostname en el servidor:

```dotenv
CAPTCHA_HOSTNAMES=ejemplo.com,www.ejemplo.com
```

La lista debe corresponder a los hostnames del sitio real. La respuesta de Google es de un solo uso y [expira a los dos minutos](https://developers.google.com/recaptcha/docs/verify). La clave privada seguirá utilizándose exclusivamente desde PHP.

Configura el transporte en `MAIL_MAILER` para recibir los mensajes de verdad. Al pasar a un envío asíncrono, comprueba reCAPTCHA en la petición y encola únicamente la consulta ya validada.

## Comprueba la validación con tests

Una prueba HTTP puede enviar los campos y comprobar el correo sin llamar a Google. Utilizaremos `Captcha::fake()` para ese escenario y `Captcha::fake(false)` cuando queramos verificar el rechazo. Ambas llamadas pertenecen únicamente a los tests.

Prepara una prueba HTTP con el siguiente comando:

```bash
php artisan make:test ContactFormTest --phpunit
```

Completa el test generado con estas importaciones y el método que envía una consulta válida:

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

Comprueba el resultado utilizando `php artisan test --filter=ContactFormTest`. Revisa además que un token vacío, rechazado o repetido impida el envío.

## Finalizando

Ya tienes reCAPTCHA funcionando entre Vue y Laravel, con validación de servidor y respuestas JSON. Puedes reutilizar el componente en otros formularios cambiando el endpoint y las reglas. Para avanzar hacia una aplicación con navegación mediante Inertia también puedes consultar el [login con Laravel y Vue](/login-sin-contrasena-laravel-vue/).

- ::: if-published post="integrar-turnstile-laravel-vue"
  **Turnstile con Vue**: [Cómo integrar Turnstile en Laravel con Vue](/integrar-turnstile-laravel-vue/).
  :::

- ::: if-published post="integrar-recaptcha-laravel"
  **reCAPTCHA con Blade**: [Cómo integrar reCAPTCHA en Laravel](/integrar-recaptcha-laravel/).
  :::

- ::: if-published post="integrar-recaptcha-laravel-livewire"
  **reCAPTCHA con Livewire**: [Cómo integrar reCAPTCHA en Laravel con Livewire](/integrar-recaptcha-laravel-livewire/).
  :::

- ::: if-published post="integrar-recaptcha-laravel-react"
  **reCAPTCHA con React**: [Cómo integrar reCAPTCHA en Laravel con React](/integrar-recaptcha-laravel-react/).
  :::

- ::: if-published post="integrar-recaptcha-laravel-svelte"
  **reCAPTCHA con Svelte**: [Cómo integrar reCAPTCHA en Laravel con Svelte](/integrar-recaptcha-laravel-svelte/).
  :::

Esto ha sido todo. ¡Espero que te resulte útil!
