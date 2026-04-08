public class TesteFuncional {

     public int soma(int a, int b){
        return a+b;
    }

    public int dividir(int a, int b){
        return a/b;
    }

     public String resultado(int a, int b){

        return String.format("%s / %s", a, b);
    }
    public static void main(String[] args) {
        TesteFuncional teste = new TesteFuncional();
        teste.soma(5, +6);

    }


}
