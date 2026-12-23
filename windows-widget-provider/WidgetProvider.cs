using System.Collections.Generic;
using System.Threading;
using Microsoft.Windows.Widgets;
using Microsoft.Windows.Widgets.Providers;

namespace Vaultix.WidgetProvider;

/// <summary>
/// Реальный Windows App SDK IWidgetProvider. Виджет показывает только
/// allowlist состояния и никогда не читает SQLite, DEK или секретные DTO.
/// </summary>
internal sealed class WidgetProvider : IWidgetProvider
{
    internal const string ClassId = "9F3D4F10-7A32-4C2E-9B6A-3A7D9E8C1F42";
    private const string DefinitionId = "Vaultix.LockStatus";

    private const string LockedCardTemplate = """
        {
          "$schema": "http://adaptivecards.io/schemas/adaptive-card.json",
          "type": "AdaptiveCard",
          "version": "1.5",
          "body": [
            { "type": "TextBlock", "text": "Vaultix", "weight": "Bolder", "size": "Large", "wrap": true },
            { "type": "TextBlock", "text": "Хранилище заблокировано", "weight": "Bolder", "color": "Good", "wrap": true },
            { "type": "TextBlock", "text": "Данные защищены мастер-паролем.", "isSubtle": true, "wrap": true }
          ]
        }
        """;

    private const string UnlockedCardTemplate = """
        {
          "$schema": "http://adaptivecards.io/schemas/adaptive-card.json",
          "type": "AdaptiveCard",
          "version": "1.5",
          "body": [
            { "type": "TextBlock", "text": "Vaultix", "weight": "Bolder", "size": "Large", "wrap": true },
            { "type": "TextBlock", "text": "Хранилище разблокировано", "weight": "Bolder", "color": "Warning", "wrap": true },
            { "type": "TextBlock", "text": "Откройте приложение, чтобы управлять записями.", "isSubtle": true, "wrap": true }
          ]
        }
        """;

    private const string UnavailableCardTemplate = """
        {
          "$schema": "http://adaptivecards.io/schemas/adaptive-card.json",
          "type": "AdaptiveCard",
          "version": "1.5",
          "body": [
            { "type": "TextBlock", "text": "Vaultix", "weight": "Bolder", "size": "Large", "wrap": true },
            { "type": "TextBlock", "text": "Состояние недоступно", "weight": "Bolder", "color": "Warning", "wrap": true },
            { "type": "TextBlock", "text": "Откройте Vaultix, чтобы проверить состояние хранилища.", "isSubtle": true, "wrap": true }
          ]
        }
        """;

    private static readonly object StateGate = new();
    private static readonly Dictionary<string, string> RunningWidgets = new(StringComparer.Ordinal);
    private static readonly ManualResetEventSlim NoWidgetsRemain = new(false);
    private static volatile string CurrentStatus = "unavailable";
    private static long LastStatusTimestampMs;
    private static int StatusMarkedUnavailable = 1;

    public WidgetProvider()
    {
        // Восстанавливаем закреплённые экземпляры после перезапуска процесса или системы.
        foreach (var widgetInfo in WidgetManager.GetDefault().GetWidgetInfos())
        {
            var context = widgetInfo.WidgetContext;
            if (context.DefinitionId != DefinitionId)
            {
                continue;
            }

            lock (StateGate)
            {
                RunningWidgets[context.Id] = context.DefinitionId;
            }
        }
    }

    public void CreateWidget(WidgetContext widgetContext)
    {
        if (widgetContext.DefinitionId != DefinitionId)
        {
            return;
        }

        lock (StateGate)
        {
            NoWidgetsRemain.Reset();
            RunningWidgets[widgetContext.Id] = widgetContext.DefinitionId;
        }

        UpdateWidget(widgetContext.Id, CurrentStatus);
    }

    public void DeleteWidget(string widgetId, string customState)
    {
        _ = customState;

        lock (StateGate)
        {
            RunningWidgets.Remove(widgetId);
            if (RunningWidgets.Count == 0)
            {
                NoWidgetsRemain.Set();
            }
        }
    }

    public void OnActionInvoked(WidgetActionInvokedArgs actionInvokedArgs)
    {
        // Виджет не предоставляет действий над секретами и не получает пароли.
        _ = actionInvokedArgs;
    }

    public void OnWidgetContextChanged(WidgetContextChangedArgs contextChangedArgs)
    {
        var widgetId = contextChangedArgs.WidgetContext.Id;
        if (IsWidgetRegistered(widgetId))
        {
            UpdateWidget(widgetId, CurrentStatus);
        }
    }

    public void Activate(WidgetContext widgetContext)
    {
        if (IsWidgetRegistered(widgetContext.Id))
        {
            UpdateWidget(widgetContext.Id, CurrentStatus);
        }
    }

    public void Deactivate(string widgetId)
    {
        // Нет фонового опроса или хранения данных: при деактивации ничего не требуется.
        _ = widgetId;
    }

    internal static void WaitForShutdown()
    {
        NoWidgetsRemain.Wait();
    }

    internal static void ApplyStatusToAllWidgets(string status)
    {
        if (status is not ("locked" or "unlocked" or "unavailable"))
        {
            return;
        }

        CurrentStatus = status;
        Interlocked.Exchange(
            ref LastStatusTimestampMs,
            DateTimeOffset.UtcNow.ToUnixTimeMilliseconds());
        Interlocked.Exchange(ref StatusMarkedUnavailable, 0);

        RefreshAllWidgets(status);
    }

    internal static void MarkStatusUnavailableIfStale()
    {
        var lastStatus = Interlocked.Read(ref LastStatusTimestampMs);
        if (lastStatus == 0)
        {
            return;
        }

        var age = DateTimeOffset.UtcNow.ToUnixTimeMilliseconds() - lastStatus;
        if (age < 6_000 || CurrentStatus == "unavailable")
        {
            return;
        }

        if (Interlocked.Exchange(ref StatusMarkedUnavailable, 1) == 0)
        {
            CurrentStatus = "unavailable";
            RefreshAllWidgets("unavailable");
        }
    }

    private static void RefreshAllWidgets(string status)
    {
        try
        {
            foreach (var widgetInfo in WidgetManager.GetDefault().GetWidgetInfos())
            {
                var context = widgetInfo.WidgetContext;
                if (context.DefinitionId == DefinitionId)
                {
                    UpdateWidget(context.Id, status);
                }
            }
        }
        catch (Exception exception)
        {
            System.Diagnostics.Trace.TraceError(
                $"Unable to refresh Vaultix widgets: {exception}");
        }
    }

    private static bool IsWidgetRegistered(string widgetId)
    {
        lock (StateGate)
        {
            return RunningWidgets.ContainsKey(widgetId);
        }
    }

    private static void UpdateWidget(string widgetId, string status)
    {
        try
        {
            var template = status switch
            {
                "locked" => LockedCardTemplate,
                "unlocked" => UnlockedCardTemplate,
                _ => UnavailableCardTemplate
            };

            var update = new WidgetUpdateRequestOptions(widgetId)
            {
                Template = template,
                Data = "{}",
                CustomState = status
            };

            WidgetManager.GetDefault().UpdateWidget(update);
        }
        catch (Exception exception)
        {
            // Ошибка обновления виджета не должна завершать COM server.
            System.Diagnostics.Trace.TraceError(
                $"Unable to update Vaultix widget '{widgetId}': {exception}");
        }
    }
}
