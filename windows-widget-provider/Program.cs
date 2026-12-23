using System.Runtime.InteropServices;
using Vaultix.WidgetProvider;
using Vaultix.WidgetProvider.Com;
using WinRT;

// Инициализируем COM MTA и WinRT wrappers до регистрации COM class factory.
Marshal.ThrowExceptionForHR(
    NativeMethods.CoInitializeEx(IntPtr.Zero, NativeMethods.CoinitMultithreaded));
ComWrappersSupport.InitializeComWrappers();

var classId = Guid.Parse(WidgetProvider.ClassId);
var factory = new WidgetProviderFactory<WidgetProvider>();

// Регистрируем out-of-process COM class factory для Windows Widgets Host.
Marshal.ThrowExceptionForHR(
    NativeMethods.CoRegisterClassObject(
        classId,
        factory,
        NativeMethods.ClsctxLocalServer,
        NativeMethods.RegclsMultipleUse,
        out var registrationCookie));

WidgetStatusPipeServer.Start();

try
{
    // Процесс живёт независимо от окна Tauri и восстанавливает закреплённые виджеты.
    WidgetProvider.WaitForShutdown();
}
finally
{
    var revokeResult = NativeMethods.CoRevokeClassObject(registrationCookie);
    if (revokeResult < 0)
    {
        System.Diagnostics.Trace.TraceError(
            $"CoRevokeClassObject failed: 0x{revokeResult:X8}");
    }

    // Не даём сборщику мусора освободить COM factory до снятия регистрации.
    GC.KeepAlive(factory);
    NativeMethods.CoUninitialize();
}

internal static class NativeMethods
{
    internal const uint ClsctxLocalServer = 0x4;
    internal const uint RegclsMultipleUse = 0x1;
    internal const uint CoinitMultithreaded = 0x0;

    [DllImport("ole32.dll", PreserveSig = true)]
    internal static extern int CoInitializeEx(IntPtr reserved, uint concurrencyModel);

    [DllImport("ole32.dll", PreserveSig = true)]
    internal static extern int CoRegisterClassObject(
        [MarshalAs(UnmanagedType.LPStruct)] Guid classId,
        [MarshalAs(UnmanagedType.IUnknown)] object classFactory,
        uint context,
        uint flags,
        out uint registrationCookie);

    [DllImport("ole32.dll", PreserveSig = true)]
    internal static extern int CoRevokeClassObject(uint registrationCookie);

    [DllImport("ole32.dll")]
    internal static extern void CoUninitialize();
}
