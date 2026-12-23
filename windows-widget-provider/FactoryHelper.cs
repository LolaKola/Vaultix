using System.Runtime.InteropServices;
using Microsoft.Windows.Widgets.Providers;
using WinRT;

namespace Vaultix.WidgetProvider.Com;

internal static class ComGuids
{
    internal const string IClassFactory = "00000001-0000-0000-C000-000000000046";
}

/// <summary>COM IClassFactory для активации IWidgetProvider через CoCreateInstance.</summary>
[ComVisible(true)]
[InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
[Guid(ComGuids.IClassFactory)]
internal interface IClassFactory
{
    [PreserveSig]
    int CreateInstance(IntPtr outerUnknown, ref Guid interfaceId, out IntPtr instance);

    [PreserveSig]
    int LockServer(bool lockServer);
}

[ComVisible(true)]
[ClassInterface(ClassInterfaceType.None)]
internal sealed class WidgetProviderFactory<T> : IClassFactory
    where T : IWidgetProvider, new()
{
    public int CreateInstance(
        IntPtr outerUnknown,
        ref Guid interfaceId,
        out IntPtr instance)
    {
        instance = IntPtr.Zero;

        if (outerUnknown != IntPtr.Zero)
        {
            return ClassENoAggregation;
        }

        IntPtr provider = IntPtr.Zero;
        try
        {
            provider = MarshalInspectable<IWidgetProvider>.FromManaged(new T());
            return Marshal.QueryInterface(provider, in interfaceId, out instance);
        }
        catch (Exception exception)
        {
            System.Diagnostics.Trace.TraceError(
                $"Unable to create Vaultix IWidgetProvider: {exception}");
            return Marshal.GetHRForException(exception);
        }
        finally
        {
            if (provider != IntPtr.Zero)
            {
                Marshal.Release(provider);
            }
        }
    }

    int IClassFactory.LockServer(bool lockServer)
    {
        _ = lockServer;
        return 0;
    }

    private const int ClassENoAggregation = unchecked((int)0x80040110);
}
