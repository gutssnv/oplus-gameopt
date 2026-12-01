// vendor.oplus.hardware.gameopt.IGameCallback
//
// Recovered from the shipped AIDL Java backend (V1) in:
//   system_ext/framework/vendor.oplus.hardware.gameopt-V1-java.jar
// Transaction ids are FIRST_CALL_TRANSACTION + declaration order.
package vendor.oplus.hardware.gameopt;

@VintfStability
interface IGameCallback {
    void onNotify(String json);
    void onReadTop(String json);
    void onFrameLimit(String json);
    void onBigDataReport(String json);
    void onNotifyTemp(String json);
    void onFrameProduce(String json);
    void onInputCollect(String json);
    void onCommonCall(String json, int type);
}
