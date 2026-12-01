// vendor.oplus.hardware.gameopt.IGameOptHalService (version 1)
//
// Matches the V1 Java backend in system_ext/framework and the AIDL entry in
// system/system/etc/vintf/compatibility_matrix.device.xml of the target ROM.
// Transaction ids are FIRST_CALL_TRANSACTION + declaration order:
//   1 notifyGameInfo   2 notifySFBufferProduced   3 notifyTGPAfps
//   4 setCallback      5 setKeyThread             6 unsetCallback
package vendor.oplus.hardware.gameopt;

@VintfStability
interface IGameOptHalService {
    void notifyGameInfo(int type, String jsonData);
    void notifySFBufferProduced(int surfaceId, long produceTime);
    int notifyTGPAfps(int tgpaId);
    int setCallback(IGameCallback callback);
    void setKeyThread(String keyThread);
    int unsetCallback(IGameCallback callback);
}
