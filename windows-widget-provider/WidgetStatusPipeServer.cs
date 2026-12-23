using System.IO.Pipes;
using System.Text.Json;
using System.Text.Json.Serialization;

namespace Vaultix.WidgetProvider;

/// <summary>
/// Принимает только allowlist статуса от Vaultix backend.
/// Канал ограничен текущим Windows-пользователем и не передаёт данные записей.
/// </summary>
internal static class WidgetStatusPipeServer
{
    private const string PipeName = "Vaultix.WidgetProvider.Status.v1";
    private const int MaxMessageBytes = 128;

    internal static void Start()
    {
        // COM provider не должен блокировать поток активации Widgets Host.
        _ = Task.Run(RunAsync);
    }

    private static async Task RunAsync()
    {
        while (true)
        {
            try
            {
                await using var pipe = new NamedPipeServerStream(
                    PipeName,
                    PipeDirection.In,
                    1,
                    PipeTransmissionMode.Byte,
                    PipeOptions.Asynchronous | PipeOptions.CurrentUserOnly);

                using var timeout = new CancellationTokenSource(TimeSpan.FromSeconds(3));
                await pipe.WaitForConnectionAsync(timeout.Token);

                var state = await ReadStateAsync(pipe, timeout.Token);
                if (state is not null)
                {
                    WidgetProvider.ApplyStatusToAllWidgets(state);
                }
            }
            catch (OperationCanceledException)
            {
                // Клиент не завершил короткое сообщение за отведённое время.
                WidgetProvider.MarkStatusUnavailableIfStale();
            }
            catch (Exception exception)
            {
                // Ошибка IPC не должна завершать COM provider или Windows Widgets Host.
                System.Diagnostics.Trace.TraceError(
                    $"Vaultix widget status pipe error: {exception}");
                WidgetProvider.MarkStatusUnavailableIfStale();
                await Task.Delay(TimeSpan.FromMilliseconds(500));
            }
        }
    }

    private static async Task<string?> ReadStateAsync(
        NamedPipeServerStream pipe,
        CancellationToken cancellationToken)
    {
        var buffer = new byte[MaxMessageBytes];
        var length = 0;

        while (length < buffer.Length)
        {
            var read = await pipe.ReadAsync(
                buffer.AsMemory(length, 1),
                cancellationToken);

            if (read == 0)
            {
                return null;
            }

            if (buffer[length] == (byte)'\n')
            {
                var message = JsonSerializer.Deserialize<WidgetStatusMessage>(
                    buffer.AsSpan(0, length));

                if (message is null || message.Version != 1)
                {
                    return null;
                }

                return message.State is "locked" or "unlocked" or "unavailable"
                    ? message.State
                    : null;
            }

            length += read;
        }

        return null;
    }

    private sealed record WidgetStatusMessage(
        [property: JsonPropertyName("version")] int Version,
        [property: JsonPropertyName("state")] string State);
}
